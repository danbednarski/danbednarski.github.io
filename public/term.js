// Progressive enhancement for the prompt. Without this file the form is a plain
// GET to /run and every command costs a page load; with it the same form is
// submitted by fetch and only the .output fragment of the reply is spliced in,
// so a session accumulates like a real terminal.
//
// Deliberately, nothing here knows the command table: the worker stays the
// single source of truth for what `ls` or `who` print. `clear` is the one
// exception, and only because wiping local scrollback has no server side (the
// worker still accepts it, and no-JS gets the same effect from the reload).
addEventListener('load', () => {
  const term = document.getElementById('terminal');
  const form = term && term.querySelector('form.prompt');
  if (!form) return;
  const input = form.querySelector('input[name=cmd]');
  const caret = form.querySelector('.caret');
  document.body.classList.add('js');
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) {
    const v = document.querySelector('#sigil video');
    if (v) { v.removeAttribute('autoplay'); v.pause(); }
  }

  const hist = [];
  let hi = 0;

  const scroll = () => form.scrollIntoView({ block: 'nearest' });

  // one measurement is enough: the prompt is monospace, so the caret sits at
  // (label width + column * advance) and never needs re-measuring per keystroke
  const chW = (() => {
    const s = document.createElement('span');
    s.textContent = '0'.repeat(20);
    s.style.cssText = 'position:absolute;visibility:hidden;white-space:pre;font:inherit';
    form.appendChild(s);
    const w = s.offsetWidth / 20;
    s.remove();
    return w;
  })();
  const place = () => {
    if (!caret) return;
    caret.style.left = (input.offsetLeft + input.selectionStart * chW) + 'px';
    caret.style.width = Math.max(2, Math.round(chW)) + 'px';
  };
  for (const ev of ['input', 'keyup', 'click', 'focus']) input.addEventListener(ev, place);
  // autofocus scrolls a phone straight past the sigil to the prompt; a bare
  // visit should open at the top
  if (!location.search) scrollTo(0, 0);
  place();

  const echo = (text) => {
    const d = document.createElement('div');
    d.className = 'echo';
    d.textContent = 'guest@pears:~ $ ' + text;
    term.insertBefore(d, form);
  };

  const run = async (url, init) => {
    let res;
    try { res = await fetch(url, init); } catch { return; }
    // `cd books` and friends answer with a redirect; fetch follows it, so the
    // only sane thing left is to actually go there
    if (res.redirected) { location.href = res.url; return; }
    const doc = new DOMParser().parseFromString(await res.text(), 'text/html');
    let pass = null;
    for (const el of doc.querySelectorAll('#terminal .output')) {
      term.insertBefore(el, form);
      pass = pass || el.querySelector('input[type=password]');
    }
    scroll();
    // gpg --decrypt just printed a passphrase field: that is where typing goes
    (pass || input).focus();
    place();
  };

  // One delegated handler: the command prompt, plus the passphrase form that
  // `gpg --decrypt` prints into the scrollback (a real POST to /decrypt).
  term.addEventListener('submit', (e) => {
    const f = e.target;
    e.preventDefault();
    if (f !== form) {
      run(f.action, { method: 'POST', body: new URLSearchParams(new FormData(f)) });
      const block = f.closest('.output');
      if (block) block.remove();   // the passphrase prompt has been consumed
      return;
    }
    const cmd = input.value.trim();
    input.value = '';
    place();
    echo(cmd);
    if (!cmd) { scroll(); return; }
    hist.push(cmd);
    hi = hist.length;
    if (cmd === 'clear') {
      for (const n of term.querySelectorAll('.output, .echo')) n.remove();
      return;
    }
    run('/run?cmd=' + encodeURIComponent(cmd));
  });

  // the command names in the welcome line run as if typed
  term.addEventListener('click', (e) => {
    const a = e.target.closest('a.cmd');
    if (!a || e.metaKey || e.ctrlKey || e.shiftKey) return;
    e.preventDefault();
    input.value = a.dataset.cmd;
    form.requestSubmit();
  });

  input.addEventListener('keydown', (e) => {
    if (e.key !== 'ArrowUp' && e.key !== 'ArrowDown') return;
    if (!hist.length) return;
    e.preventDefault();
    hi = Math.max(0, Math.min(hist.length, hi + (e.key === 'ArrowUp' ? -1 : 1)));
    input.value = hi < hist.length ? hist[hi] : '';
    input.setSelectionRange(input.value.length, input.value.length);
    place();
  });

  // clicking anywhere in the scrollback puts you back on the prompt, like a
  // terminal emulator - but not when you are selecting text to copy
  term.addEventListener('mouseup', () => {
    if (!String(getSelection())) input.focus();
  });
});
