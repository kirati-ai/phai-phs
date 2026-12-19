// The sliding pictures (parts/shots.phs), as phai-os's site has them: the next one every 5 s while
// they are on screen, dots, a pause; a click opens the picture large in a window of its own.
// What if: no script (the row still scrolls by hand); reduced motion (nothing moves by itself);
// a click on Pause or a dot (the timer starts anew); the window open (the row waits); the tab
// hidden (no moves saved up); one picture alone (no arrows).
(() => {
    const th = document.documentElement.lang !== 'en', still = matchMedia('(prefers-reduced-motion: reduce)').matches;
    const el = (tag, cls, text) => { const e = document.createElement(tag); if (cls) e.className = cls; if (text) e.textContent = text; return e; };
    const button = (cls, text, name) => { const b = el('button', cls, text); b.type = 'button'; b.setAttribute('aria-label', name); b.title = name; return b; };

    const win = el('dialog', 'shot-win'), big = el('img'), words = el('p'), count = el('span', 'count');
    const shut = button('shut', '✕', th ? 'ปิด' : 'Close'), prev = button('step prev', '‹', th ? 'รูปก่อนหน้า' : 'Previous'), next = button('step next', '›', th ? 'รูปถัดไป' : 'Next');
    const foot = el('div', 'shot-words'); foot.append(count, words);
    win.setAttribute('aria-label', th ? 'ดูรูปใหญ่' : 'The picture, large');
    win.append(big, foot, shut, prev, next);
    document.body.append(win);
    let group = [], at = 0;
    const show = (i) => {
        at = (i + group.length) % group.length;
        const img = group[at].querySelector('img'), cap = group[at].querySelector('figcaption');
        big.width = img.width ? img.getAttribute('width') : 1280; big.height = img.getAttribute('height') || 800;
        big.src = img.src; big.alt = img.alt;
        words.replaceChildren(...[...cap.childNodes].map((n) => n.cloneNode(true)));
        count.textContent = `${at + 1} / ${group.length}`;
        prev.hidden = next.hidden = group.length < 2;
    };
    shut.addEventListener('click', () => win.close());
    prev.addEventListener('click', () => show(at - 1));
    next.addEventListener('click', () => show(at + 1));
    win.addEventListener('click', (e) => { if (e.target === win) win.close(); });
    win.addEventListener('keydown', (e) => { if (e.key === 'ArrowRight') show(at + 1); if (e.key === 'ArrowLeft') show(at - 1); });
    let from = null;
    big.addEventListener('pointerdown', (e) => { from = e.clientX; e.preventDefault(); });
    win.addEventListener('pointerup', (e) => { if (from !== null && Math.abs(e.clientX - from) > 50) show(at + (e.clientX < from ? 1 : -1)); from = null; });

    for (const box of document.querySelectorAll('[data-shots]')) {
        const row = box.querySelector('.slides'), slides = [...box.querySelectorAll('.slide')], dots = box.querySelector('.dots'), pause = box.querySelector('.pause');
        let on = 0, timer = 0, seen = false, paused = still;
        const place = (i) => slides[i].offsetLeft - slides[0].offsetLeft;
        const mark = () => [...dots.children].forEach((d, i) => d.setAttribute('aria-current', String(i === on)));
        const go = (i) => { on = (i + slides.length) % slides.length; row.scrollTo({ left: place(on), behavior: still ? 'auto' : 'smooth' }); mark(); };
        const run = () => { clearInterval(timer); if (!paused && seen) timer = setInterval(() => { if (!win.open && !document.hidden) go(on + 1); }, 5000); };
        const say = () => { pause.textContent = paused ? '▶' : '❚❚'; const name = paused ? pause.dataset.play : pause.dataset.pause; pause.setAttribute('aria-label', name); pause.title = name; };
        slides.forEach((s, i) => {
            const d = button('', '', `${i + 1} / ${slides.length}`);
            d.addEventListener('click', () => { go(i); run(); });
            dots.append(d);
            s.tabIndex = 0; s.setAttribute('role', 'button'); s.setAttribute('aria-haspopup', 'dialog');
            const open = () => { group = slides; show(i); win.showModal(); };
            s.addEventListener('click', open);
            s.addEventListener('keydown', (e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); open(); } });
        });
        pause.hidden = false; say(); mark();
        pause.addEventListener('click', () => { paused = !paused; say(); run(); });
        // moved by hand: the dots follow once it rests (the last one cannot reach the left edge)
        let rest = 0;
        row.addEventListener('scroll', () => {
            clearTimeout(rest);
            rest = setTimeout(() => {
                const x = row.scrollLeft, end = row.scrollWidth - row.clientWidth;
                if (Math.abs(Math.min(place(on), end) - x) < 4) return;
                on = slides.reduce((b, _, i) => Math.abs(place(i) - x) < Math.abs(place(b) - x) ? i : b, 0); mark();
            }, 120);
        }, { passive: true });
        row.addEventListener('pointerdown', run);
        new IntersectionObserver((es) => { seen = es[es.length - 1].isIntersecting; run(); }, { threshold: .4 }).observe(box);
    }
})();
