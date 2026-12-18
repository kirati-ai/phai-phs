// ภาษาไผ่ · PHS: how long phs took for a page, from its Server-Timing header (every answer of phs
// carries "phs;dur=MS"), measured from the visitor's machine on /speed. The line at the end of every
// page is PHS's own signature, written by phs itself (crates/phs/src/sign.rs), no script needed. Nothing is sent anywhere: it only reads what the browser already has.
// The page another PHS site's signature came from (?ms=) is written by the page itself (pages/speed.phs, came_from).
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
  // The visitor's machine, as far as the browser tells a website (the owner, 2026-12-18: "ตรวจเครื่อง
  // user ด้วยว่า ใช้ cpu, ram"): threads of the CPU, memory rounded (Chrome and Edge only, at most "8 GB
  // or more"), the system, the browser, the screen, the network's kind. Shown here, sent nowhere. What
  // if: a browser tells none of it (the row says so), userAgentData is missing or refuses (the
  // userAgent's words are kept), a value is odd (only numbers and known words are written, as text).
  function machine() {
    var box = document.getElementById("machine"), out = document.getElementById("machine-out");
    if (!box || !out) return;
    var d = box.dataset, nav = navigator, ua = String(nav.userAgent || "");
    var m = {};
    function os() {
      var a;
      if (/Windows NT 10/.test(ua)) return "Windows 10 / 11";
      if (/Windows/.test(ua)) return "Windows";
      if ((a = /Android ([0-9.]+)/.exec(ua))) return "Android " + a[1];
      if ((a = /(?:iPhone|iPad|iPod).* OS ([0-9_]+)/.exec(ua))) return "iOS " + a[1].replace(/_/g, ".");
      if (/Mac OS X/.test(ua)) return "macOS";
      if (/CrOS/.test(ua)) return "ChromeOS";
      if (/Linux/.test(ua)) return "Linux";
      return "";
    }
    function browser() {
      var a;
      if ((a = /Edg\/([0-9]+)/.exec(ua))) return "Edge " + a[1];
      if ((a = /OPR\/([0-9]+)/.exec(ua))) return "Opera " + a[1];
      if ((a = /Firefox\/([0-9]+)/.exec(ua))) return "Firefox " + a[1];
      if ((a = /Chrome\/([0-9]+)/.exec(ua))) return "Chrome " + a[1];
      if ((a = /Version\/([0-9]+).*Safari/.exec(ua))) return "Safari " + a[1];
      return "";
    }
    function arch() {
      if (/aarch64|arm64/i.test(ua)) return "ARM64";
      if (/x86_64|x64|Win64|WOW64|amd64/i.test(ua)) return "x86-64";
      return "";
    }
    m.os = os(); m.browser = browser(); m.arch = arch();
    function draw() {
      out.textContent = "";
      function row(label, value) {
        var dt = document.createElement("dt"), dd = document.createElement("dd");
        dt.textContent = label; dd.textContent = value || d.unknown;
        out.appendChild(dt); out.appendChild(dd);
      }
      row(d.os, m.os);
      row(d.browser, m.browser);
      var n = Number(nav.hardwareConcurrency);
      var cpu = n > 0 && n < 4096 ? Math.floor(n) + " " + d.threads : "";
      if (cpu && m.arch) cpu += " · " + m.arch;
      row(d.cpu, cpu);
      var r = Number(nav.deviceMemory);
      row(d.ram, r > 0 ? (r >= 8 ? d.ramMore : d.ramAbout + " " + r + " GB") : "");
      var s = window.screen, px = Number(window.devicePixelRatio) || 1;
      row(d.screen, s && s.width > 0 ? Math.round(s.width) + " × " + Math.round(s.height) + (px !== 1 ? " · " + Math.round(px * 100) + " %" : "") : "");
      var c = nav.connection, net = "";
      if (c && /^(slow-2g|2g|3g|4g)$/.test(c.effectiveType || "")) {
        net = c.effectiveType + (Number(c.downlink) > 0 ? " · ~" + Number(c.downlink) + " Mbps" : "");
      }
      row(d.net, net);
      box.hidden = false;
    }
    draw();
    // Chrome and Edge tell more when asked: Windows 11 apart from 10, the processor's family
    try {
      var h = nav.userAgentData && nav.userAgentData.getHighEntropyValues;
      if (h) {
        nav.userAgentData.getHighEntropyValues(["platformVersion", "architecture", "bitness"]).then(function (v) {
          var major = parseInt(String(v.platformVersion || "").split(".")[0], 10);
          if (nav.userAgentData.platform === "Windows" && major > 0) m.os = major >= 13 ? "Windows 11" : "Windows 10";
          if (v.architecture === "arm") m.arch = v.bitness === "64" ? "ARM64" : "ARM";
          else if (v.architecture === "x86") m.arch = v.bitness === "64" ? "x86-64" : "x86";
          draw();
        }, function () {});
      }
    } catch (e) {}
  }
  function start() { show(); measure(); machine(); }
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", start); else start();
})();
