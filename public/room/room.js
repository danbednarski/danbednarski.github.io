// Walking + Mimikyu following. The furniture layout is read from the DOM
// (offset rects), so the CSS stays the single source of truth for where
// things are; there is no second copy of the room in here.
// Runs on window load, not DOMContentLoaded: sprite heights are auto, so the
// dimensions captured below are 0 until the images have actually loaded.
addEventListener('load', () => {
  const $ = (s) => document.querySelector(s);
  const room = $('.room'), player = $('.player'), mimi = $('.mimikyu');
  if (!room || !player || !mimi) return;

  const DIRS = {
    ArrowUp: [0, -1, 'up'], ArrowDown: [0, 1, 'down'],
    ArrowLeft: [-1, 0, 'left'], ArrowRight: [1, 0, 'right'],
  };
  const SPEED = 150;        // px/s
  const STEP_EVERY = 0.16;  // seconds per walk-cycle frame flip
  const LAG = 14;           // moving frames mimikyu trails behind

  // preload the walk frames so the first step does not flicker
  for (const d of ['up', 'down', 'left', 'right'])
    for (const f of ['still', 'step']) { const i = new Image(); i.src = `/room/${d}_${f}.png`; }

  const box = (el) => ({ x: el.offsetLeft, y: el.offsetTop, w: el.offsetWidth, h: el.offsetHeight });
  const obstacles = ['.desk', '.shelf', '.chess'].map((s) => box($(s)));
  const floor = box($('.floor'));

  let px = player.offsetLeft, py = player.offsetTop;
  let mx = mimi.offsetLeft, my = mimi.offsetTop;
  const pw = player.offsetWidth, ph = player.offsetHeight;
  const mw = mimi.offsetWidth, mh = mimi.offsetHeight;
  let facing = 'down', stepT = 0, stepFrame = false, goal = null;
  const keys = {}, trail = [];

  // collide with the feet, not the whole sprite, so heads overlap furniture
  // the way they do in top-down RPGs
  const feet = (x, y) => ({ x: x + pw * 0.22, y: y + ph * 0.7, w: pw * 0.56, h: ph * 0.3 });
  const hits = (a, b) => a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y;
  const blocked = (x, y) => {
    const f = feet(x, y);
    if (f.x < 0 || f.x + f.w > room.clientWidth) return true;
    if (f.y < floor.y || f.y + f.h > room.clientHeight) return true;
    return obstacles.some((o) => hits(f, o));
  };

  addEventListener('keydown', (e) => { if (DIRS[e.key]) { keys[e.key] = true; e.preventDefault(); } });
  addEventListener('keyup', (e) => { if (DIRS[e.key]) keys[e.key] = false; });

  let last = performance.now();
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
        mimi.src = Math.abs(gx) > Math.abs(gy)
          ? `/room/companion_${gx < 0 ? 'left' : 'right'}.png`
          : `/room/companion_${gy < 0 ? 'up' : 'down'}.png`;
      }
      if (dist <= mstep) { [mx, my] = goal; goal = null; }
      else { mx += (gx / dist) * mstep; my += (gy / dist) * mstep; }
    }

    player.src = `/room/${facing}_${moving && stepFrame ? 'step' : 'still'}.png`;
    player.style.left = px + 'px'; player.style.top = py + 'px';
    mimi.style.left = mx + 'px'; mimi.style.top = my + 'px';
    requestAnimationFrame(tick);
  }
  requestAnimationFrame(tick);
});
