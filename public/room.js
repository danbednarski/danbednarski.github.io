// Walking + Mimikyu following. Every sprite frame is already an <img> in the
// page (loaded once, with the page), so animation is a class flip - zero
// network requests while walking. The furniture layout is read from the DOM
// (offset rects): the CSS stays the single source of truth for where things
// are; there is no second copy of the room in here.
addEventListener('load', () => {
  const $ = (s) => document.querySelector(s);
  const room = $('.room'), player = $('.player'), mimi = $('.mimikyu');
  const toggle = document.getElementById('room-toggle');   // absent on /room
  if (!room || !player || !mimi) return;

  const DIRS = {
    ArrowUp: [0, -1, 'up'], ArrowDown: [0, 1, 'down'],
    ArrowLeft: [-1, 0, 'left'], ArrowRight: [1, 0, 'right'],
  };
  const SPEED = 150;        // px/s
  const STEP_EVERY = 0.16;  // seconds per walk-cycle frame flip
  const GAP = 52;           // px of path between mimikyu and the player: side by
                            // side the sprites just touch. Distance, not frames,
                            // so it is the same at 60Hz and 120Hz.
  // Path length with vertical steps counted short: the sprites are taller than
  // wide, so a one-step gap is longer up and down (~72px) or she stands on your
  // head walking down.
  const len = (x, y) => Math.hypot(x, y * 0.72);
  // Which way a move faces. Ties go sideways, as for the player (the arrow
  // loop below ends on left/right), so diagonals do not flicker.
  const dir = (x, y) => Math.abs(x) * 1.1 >= Math.abs(y) ? (x < 0 ? 'left' : 'right') : (y < 0 ? 'up' : 'down');

  const setFrame = (wrap, name) => {
    if (wrap._f === name) return;
    wrap._f = name;
    for (const img of wrap.children) img.classList.toggle('on', img.dataset.f === name);
  };

  // Everything measured from the live layout, so it must run while the room is
  // visible: a display:none modal has no rects. Hence start-on-first-open.
  let px, py, mx, my, pw, ph, mw, mh, obstacles, spots, floor, door;
  let facing = 'down', stepT = 0, stepFrame = false, started = false;
  let target = null;        // where a tap or click asked to walk to, in feet coords
  let spot = null;          // the piece of furniture within reach, if any
  const keys = {};
  let trail = [];           // the player's recent path (centre x, baseline y), oldest first
  const hint = $('.roomnote .hint'), hintText = hint && hint.textContent;

  // The point GAP px back along the path; anything older is dropped. Null while
  // the path is still shorter than that, and she waits.
  const follow = () => {
    let left = GAP;
    for (let i = trail.length - 1; i > 0; i--) {
      const [bx, by] = trail[i], [ax, ay] = trail[i - 1];
      const seg = len(bx - ax, by - ay);
      if (seg >= left) {
        trail = trail.slice(i - 1);
        const t = left / seg;
        return [bx + (ax - bx) * t, by + (ay - by) * t];
      }
      left -= seg;
    }
    return null;
  };
  const seedTrail = () => { trail = [[mx + mw / 2, my + mh], [px + pw / 2, py + ph]]; };

  // collide with the feet, not the whole sprite, so heads overlap furniture
  // the way they do in top-down RPGs
  const feet = (x, y) => ({ x: x + pw * 0.22, y: y + ph * 0.7, w: pw * 0.56, h: ph * 0.3 });
  const hits = (a, b) => a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y;
  const blocked = (x, y) => {
    const f = feet(x, y);
    if (f.x < 0 || f.x + f.w > room.clientWidth) return true;
    if (f.y < floor.y) return true;
    // the doorway is the one gap in the bottom wall: past the floor's edge is
    // only walkable with both feet inside the opening
    if (f.y + f.h > room.clientHeight &&
        !(f.x > door.x && f.x + f.w < door.x + door.w)) return true;
    return obstacles.some((o) => hits(f, o));
  };

  // walked all the way through the door: close the modal, or on the standalone
  // /room page go back to the terminal. Reset first, so reopening does not drop
  // you back on the threshold and straight out again.
  const leave = () => {
    px = door.x + (door.w - pw) / 2; py = room.clientHeight - ph - 40;
    mx = px + pw / 2 - GAP - mw / 2; my = py + ph - mh;
    seedTrail(); target = null; facing = 'up'; setFrame(mimi, 'up');
    for (const k in keys) keys[k] = false;
    if (toggle) toggle.checked = false; else location.href = '/';
  };

  addEventListener('keydown', (e) => {
    if (toggle && e.key === 'Escape') { toggle.checked = false; return; }
    if (toggle && !toggle.checked) return;   // room closed: leave the keys to the terminal
    if (DIRS[e.key]) { keys[e.key] = true; target = null; e.preventDefault(); }
    // a focused link handles its own enter
    if (e.key === 'Enter' && !e.target.closest('a')) {
      e.preventDefault();   // or the prompt behind the modal submits
      if (spot) location.href = spot.href;
    }
  });
  addEventListener('keyup', (e) => { if (DIRS[e.key]) keys[e.key] = false; });

  // Tap or click to walk; drag to steer. The rect ratio undoes the CSS zoom on
  // small screens.
  const aim = (e) => {
    const r = room.getBoundingClientRect(), k = room.offsetWidth / r.width;
    let x = (e.clientX - r.left) * k - room.clientLeft, y = (e.clientY - r.top) * k - room.clientTop;
    // aiming at the doorway means going through it
    if (y > room.clientHeight - 24 && x > door.x && x < door.x + door.w) {
      x = door.x + door.w / 2; y = room.clientHeight + 40;
    }
    target = [x, y];
  };
  room.addEventListener('pointerdown', (e) => {
    if (!door || e.target.closest('a')) return;
    aim(e); room.setPointerCapture(e.pointerId);
  });
  room.addEventListener('pointermove', (e) => { if (door && room.hasPointerCapture(e.pointerId)) aim(e); });

  let last;
  function tick(now) {
    const dt = Math.min((now - last) / 1000, 0.05);
    last = now;

    let dx = 0, dy = 0;
    for (const k in DIRS) if (keys[k]) { dx += DIRS[k][0]; dy += DIRS[k][1]; facing = DIRS[k][2]; }
    if (dx && dy) { dx *= Math.SQRT1_2; dy *= Math.SQRT1_2; }
    if (target) {
      const tx = target[0] - (px + pw / 2);
      let ty = target[1] - (py + ph * 0.85);
      // heading out: line up with the doorway before stepping into it, or the
      // feet catch on the frame
      if (target[1] > room.clientHeight && Math.abs(tx) > 4) ty = Math.min(ty, room.clientHeight - 8 - (py + ph));
      const d = Math.hypot(tx, ty);
      if (d < 4) target = null;
      else {
        dx = tx / d; dy = ty / d;
        facing = dir(dx, dy);
      }
    }
    const moving = !!(dx || dy);
    if (moving) {
      const step = SPEED * dt, ox = px, oy = py;
      // axes tested separately so walls are slid along, not stuck to
      if (dx && !blocked(px + dx * step, py)) px += dx * step;
      if (dy && !blocked(px, py + dy * step)) py += dy * step;
      // only record actual movement: pushing against a wall must not fill the
      // trail with duplicates, or mimikyu walks up inside the player
      if (px !== ox || py !== oy) trail.push([px + pw / 2, py + ph]);
      // walked back into her: she stays put and lets you pass, rather than
      // walking through you to where you just were. The path restarts at her.
      const vx = mx + mw / 2 - (px + pw / 2), vy = my + mh - (py + ph);
      if (vx * (px - ox) + vy * (py - oy) > 0 && len(vx, vy) < GAP) trail = [[mx + mw / 2, my + mh]];
      // walked into something: stop. Losing over half the step counts, so a tap
      // past a wall does not slide along it forever. Relative to the step, not
      // a pixel count: on a fast display or a hitchy frame steps are tiny.
      if (Math.hypot(px - ox, py - oy) < step / 2) target = null;
      stepT += dt;
      if (stepT >= STEP_EVERY) { stepT = 0; stepFrame = !stepFrame; }
      if (py + ph > room.clientHeight + 10) leave();
    } else { stepFrame = false; }

    // mimikyu walks the player's own path, GAP px behind. No collision for her:
    // ghost type.
    const at = follow();
    let trotting = false;
    if (at) {
      const nx = at[0] - mw / 2, ny = at[1] - mh, gx = nx - mx, gy = ny - my;
      trotting = Math.hypot(gx, gy) > 0.1;
      if (trotting) setFrame(mimi, dir(gx, gy));
      mx = nx; my = ny;
    } else setFrame(mimi, dir(px + pw / 2 - mx - mw / 2, py + ph - my - mh));   // waiting: watch the player
    mimi.classList.toggle('moving', trotting);
    // whoever stands lower on the screen is in front
    const mimiFront = my + mh > py + ph;
    mimi.style.zIndex = mimiFront ? 1 : 0; player.style.zIndex = mimiFront ? 0 : 1;

    const f = feet(px, py);
    const near = spots.find(({ box: o }) => hits(f, { x: o.x - 12, y: o.y - 12, w: o.w + 24, h: o.h + 36 }));
    if ((near && near.el) !== spot) {
      spot = near ? near.el : null;
      if (hint) hint.textContent = spot ? spot.dataset.hint : hintText;
    }

    setFrame(player, `${facing}_${moving && stepFrame ? 'step' : 'still'}`);
    player.style.left = px + 'px'; player.style.top = py + 'px';
    mimi.style.left = mx + 'px'; mimi.style.top = my + 'px';
    requestAnimationFrame(tick);
  }

  const start = () => {
    if (started) return;
    started = true;
    requestAnimationFrame(() => {   // one frame so the just-opened modal has layout
      const box = (el) => ({ x: el.offsetLeft, y: el.offsetTop, w: el.offsetWidth, h: el.offsetHeight });
      // filtered, not mapped blind: furniture comes and goes across redesigns,
      // and a stale cached copy of this file looking for something the markup
      // dropped must not throw the whole game away
      spots = ['.desk', '.shelf'].map($).filter(Boolean).map((el) => ({ el, box: box(el) }));
      obstacles = spots.map((s) => s.box);
      floor = box($('.floor'));
      door = $('.door') ? box($('.door')) : { x: 0, y: 0, w: 0, h: 0 };
      px = player.offsetLeft; py = player.offsetTop;
      mx = mimi.offsetLeft; my = mimi.offsetTop;
      pw = player.offsetWidth; ph = player.offsetHeight;
      mw = mimi.offsetWidth; mh = mimi.offsetHeight;
      seedTrail();
      last = performance.now();
      requestAnimationFrame(tick);

      // The eruption is art, not layout: pick one of the three path sets in
      // style.css so repeat visits differ, then flag the whole view .cooled
      // once every one-shot animation in it has finished (the cloud and the
      // walk cycle loop forever, so they are filtered out or nothing resolves).
      const volcano = $('.volcano'), view = $('.window');
      if (volcano && view) {
        volcano.classList.add(['v1', 'v2', 'v3'][Math.floor(Math.random() * 3)]);
        Promise.all(view.getAnimations({ subtree: true })
          .filter((a) => a.effect.getComputedTiming().iterations !== Infinity)
          .map((a) => a.finished))
          .then(() => view.classList.add('cooled'))
          .catch(() => {});
      }
    });
  };

  if (toggle) toggle.addEventListener('change', () => { if (toggle.checked) start(); });
  else start();
});
