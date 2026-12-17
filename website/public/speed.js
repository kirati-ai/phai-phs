// ภาษาไผ่ · PHS: how long phs took for a page, from its Server-Timing header (every answer of phs
// carries "phs;dur=MS"), measured from the visitor's machine on /speed. The line at the end of every
// page is PHS's own signature, written by phs itself (crates/phs/src/sign.rs), no script needed. Nothing is sent anywhere: it only reads what the browser already has.
(function () {
  "use strict";
  function ms(v) { return v < 10 ? v.toFixed(2) : v < 100 ? v.toFixed(1) : Math.round(v).toString(); }
  function fromNav() {
    try {
      var n = performance.getEntriesByType("navigation")[0];
      var t = n && n.serverTiming && n.serverTiming.filter(function (s) { return s.name === "phs"; })[0];
      return t ? t.duration : null;
    } catch (e) { return null; }
  }
  function fromHeader(v) {
    var m = /(?:^|,)\s*phs;dur=([0-9.]+)/.exec(v || "");
    return m ? parseFloat(m[1]) : null;
  }
  function median(a) {
    var s = a.slice().sort(function (x, y) { return x - y; });
    return s.length ? (s.length % 2 ? s[(s.length - 1) / 2] : (s[s.length / 2 - 1] + s[s.length / 2]) / 2) : null;
  }
  function show() {
    var d = fromNav();
    if (d === null) return;
    var nodes = document.querySelectorAll(".took-n");
    for (var i = 0; i < nodes.length; i++) nodes[i].textContent = ms(d);
  }
  function measure() {
    var live = document.getElementById("live"), btn = document.getElementById("measure"), out = document.getElementById("live-out");
    if (!live || !btn || !out) return;
    btn.addEventListener("click", function () {
      if (btn.disabled) return;
      btn.disabled = true;
      out.hidden = false;
      out.textContent = live.dataset.wait;
      var server = [], total = [], n = 0, N = 20;
      function one() {
        if (n >= N) return done();
        n++;
        var t0 = performance.now();
        fetch("/?speed=" + n + "-" + Date.now(), { cache: "no-store", credentials: "same-origin" })
          .then(function (r) {
            return r.arrayBuffer().then(function () {
              total.push(performance.now() - t0);
              var d = fromHeader(r.headers.get("server-timing"));
              if (d !== null) server.push(d);
              one();
            });
          })
          .catch(function () { out.textContent = live.dataset.fail; again(); });
      }
      function row(label, value) {
        var dt = document.createElement("dt"), dd = document.createElement("dd");
        dt.textContent = label; dd.textContent = value;
        out.appendChild(dt); out.appendChild(dd);
      }
      function done() {
        out.textContent = "";
        if (server.length) row(live.dataset.server, ms(median(server)) + " ms");
        row(live.dataset.total, ms(median(total)) + " ms");
        row(live.dataset.times, String(total.length));
        again();
      }
      // one run at a time, then a rest: the button is no way to load the server
      function again() { setTimeout(function () { btn.disabled = false; }, 5000); }
      one();
    });
  }
  function start() { show(); measure(); }
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", start); else start();
})();
