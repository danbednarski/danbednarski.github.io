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
  const LAG = 44;           // moving frames mimikyu trails behind (~110px)

  const setFrame = (wrap, name) => {
    if (wrap._f === name) return;
    wrap._f = name;
    for (const img of wrap.children) img.classList.toggle('on', img.dataset.f === name);
  };

  // Everything measured from the live layout, so it must run while the room is
  // visible: a display:none modal has no rects. Hence start-on-first-open.
  let px, py, mx, my, pw, ph, mw, mh, obstacles, floor, door;
  let facing = 'down', stepT = 0, stepFrame = false, goal = null, started = false;
  const keys = {}, trail = [];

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
    mx = px - 46; my = py + 22;
    trail.length = 0; goal = null; facing = 'up';
    for (const k in keys) keys[k] = false;
    if (toggle) toggle.checked = false; else location.href = '/';
  };

  addEventListener('keydown', (e) => {
    if (toggle && e.key === 'Escape') { toggle.checked = false; return; }
    if (toggle && !toggle.checked) return;   // room closed: leave the keys to the terminal
    if (DIRS[e.key]) { keys[e.key] = true; e.preventDefault(); }
  });
  addEventListener('keyup', (e) => { if (DIRS[e.key]) keys[e.key] = false; });

  let last;
  function tick(now) {
    const dt = Math.min((now - last) / 1000, 0.05);
    last = now;

    let dx = 0, dy = 0;
    for (const k in DIRS) if (keys[k]) { dx += DIRS[k][0]; dy += DIRS[k][1]; facing = DIRS[k][2]; }
    if (dx && dy) { dx *= Math.SQRT1_2; dy *= Math.SQRT1_2; }
    const moving = !!(dx || dy);
    if (moving) {
      const step = SPEED * dt, ox = px, oy = py;
      // axes tested separately so walls are slid along, not stuck to
      if (dx && !blocked(px + dx * step, py)) px += dx * step;
      if (dy && !blocked(px, py + dy * step)) py += dy * step;
      // only record actual movement: pushing against a wall must not fill the
      // trail with duplicates, or mimikyu walks up inside the player
      if (px !== ox || py !== oy) trail.push([px, py]);
      stepT += dt;
      if (stepT >= STEP_EVERY) { stepT = 0; stepFrame = !stepFrame; }
      if (py + ph > room.clientHeight + 10) leave();
    } else { stepFrame = false; }

    // mimikyu replays the player's path LAG frames behind, slightly faster so
    // she never falls behind for good. No collision for her: ghost type.
    if (!goal && trail.length > LAG) {
      const [tx, ty] = trail.shift();
      goal = [tx + pw / 2 - mw / 2, ty + ph - mh];  // same centerline and baseline
    }
    if (goal) {
      const gx = goal[0] - mx, gy = goal[1] - my;
      const dist = Math.hypot(gx, gy);
      const mstep = SPEED * 1.25 * dt;
      if (dist > 0.5) {
        setFrame(mimi, Math.abs(gx) > Math.abs(gy) ? (gx < 0 ? 'left' : 'right') : (gy < 0 ? 'up' : 'down'));
      }
      if (dist <= mstep) { [mx, my] = goal; goal = null; }
      else { mx += (gx / dist) * mstep; my += (gy / dist) * mstep; }
    }
    mimi.classList.toggle('moving', !!goal);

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
      obstacles = ['.desk', '.shelf'].map($).filter(Boolean).map(box);
      floor = box($('.floor'));
      door = $('.door') ? box($('.door')) : { x: 0, y: 0, w: 0, h: 0 };
      px = player.offsetLeft; py = player.offsetTop;
      mx = mimi.offsetLeft; my = mimi.offsetTop;
      pw = player.offsetWidth; ph = player.offsetHeight;
      mw = mimi.offsetWidth; mh = mimi.offsetHeight;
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
