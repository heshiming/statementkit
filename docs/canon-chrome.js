// Canon chrome: wordmark, Install language tabs, sidebar group icons.
// All hooks are additive; each returns silently if its markup is absent.
(function () {
  var LANGS = {
    python: 1, go: 1, "node--typescript": "Node / TS",
    rust: 1, c: 1, java: 1
  };

  // Book-root prefix for this page. mdBook pre-computes the right number of
  // ../ on its own stylesheet links, so read it there instead of counting
  // URL slashes (wrong under the GitHub Pages /statementkit/ prefix).
  function rootPrefix() {
    var links = document.querySelectorAll("link[href]");
    for (var i = 0; i < links.length; i++) {
      var m = links[i].getAttribute("href").match(/^(\.\.\/)+/);
      if (m) return m[0];
    }
    return "";
  }

  function wordmark() {
    var bar = document.querySelector(".menu-bar");
    if (!bar || bar.querySelector(".sk-mark")) return;
    var a = document.createElement("a");
    a.className = "sk-mark";
    a.href = rootPrefix() + "index.html";
    a.textContent = "statementkit";
    var lb = bar.querySelector(".left-buttons") || bar;
    lb.insertBefore(a, lb.firstChild);

    var nav = document.createElement("span");
    nav.className = "sk-nav";
    [["Docs", rootPrefix() + "index.html", 1]].forEach(function (l) {
      var x = document.createElement("a");
      x.href = l[1];
      x.textContent = l[0];
      if (l[2]) x.className = "on";
      nav.appendChild(x);
    });
    var gh = document.createElement("a");
    gh.href = "https://github.com/heshiming/statementkit";
    gh.target = "_blank";
    gh.rel = "noopener";
    gh.textContent = "GitHub";
    nav.appendChild(gh);
    lb.appendChild(nav);

    var rb = bar.querySelector(".right-buttons");
    if (rb) {
      var sw = document.createElement("button");
      sw.className = "sk-srch";
      sw.type = "button";
      sw.appendChild(document.createTextNode("Search docs\u2026"));
      var kb = document.createElement("kbd");
      kb.textContent = "/";
      sw.appendChild(kb);
      sw.addEventListener("click", function () {
        var t = document.getElementById("mdbook-search-toggle");
        if (t) t.click();
      });
      rb.insertBefore(sw, rb.firstChild);
    }
    document.body.classList.add("has-sk-mark");
  }

  // h3 blocks between Install and the next h2 become a tab strip.
  function tabs() {
    var main = document.querySelector("main");
    if (!main || main.querySelector(".sk-tabs")) return;
    var h2 = main.querySelector("h2#install");
    if (!h2) return;
    var groups = [], cur = null;
    for (var n = h2.nextElementSibling; n; n = n.nextElementSibling) {
      var tag = n.tagName;
      if (/^H[12]$/.test(tag)) break;
      if (tag === "H3" && LANGS.hasOwnProperty(n.id)) {
        cur = { id: n.id, head: n, nodes: [n] };
        groups.push(cur);
      } else if (cur && tag === "H3") {
        cur = null; // h3 that is not a language: end the section
      } else if (cur) {
        cur.nodes.push(n);
      }
    }
    if (groups.length < 2) return;

    var strip = document.createElement("div");
    strip.className = "sk-tabs";
    strip.setAttribute("role", "tablist");
    var btns = groups.map(function (g) {
      var b = document.createElement("button");
      b.className = "sk-tab";
      b.type = "button";
      b.setAttribute("role", "tab");
      b.textContent = typeof LANGS[g.id] === "string" ? LANGS[g.id] : g.head.textContent.replace(/¶+$/, "").trim();
      b.addEventListener("click", function () { show(g.id, true); });
      strip.appendChild(b);
      return b;
    });

    groups.forEach(function (g) {
      var w = document.createElement("div");
      w.className = "sk-pane";
      g.nodes.forEach(function (el) { el.classList.add("sk-head-off"); w.appendChild(el); });
      h2.parentNode.insertBefore(w, h2.nextSibling);
    });
    // wrappers were inserted in reverse order; restore the original order
    groups.reverse().forEach(function (g) {
      h2.parentNode.insertBefore(g.nodes[0].parentNode, h2.nextSibling);
    });
    btns.reverse();  // keep button/pane index alignment after the reversal

    function show(id, push) {
      var wrap0 = groups[0].nodes[0].parentNode;
      var parent = wrap0.parentNode;
      groups.forEach(function (g, i) {
        var on = g.id === id;
        var w = g.nodes[0].parentNode;
        w.classList.toggle("on", on);
        btns[i].classList.toggle("on", on);
        btns[i].setAttribute("aria-selected", on ? "true" : "false");
      });
      try { localStorage.setItem("sk-tab-lang", id); } catch (e) {}
      if (push) history.replaceState(null, "", "#" + id);
    }

    h2.insertAdjacentElement("afterend", strip);
    var saved = null;
    try { saved = localStorage.getItem("sk-tab-lang"); } catch (e) {}
    var start = LANGS.hasOwnProperty(location.hash.slice(1)) ? location.hash.slice(1)
      : (LANGS.hasOwnProperty(saved) ? saved : groups[0].id);
    show(start, false);

    window.addEventListener("hashchange", function () {
      var id = location.hash.slice(1);
      if (LANGS.hasOwnProperty(id)) {
        show(id, false);
        var g = groups.filter(function (x) { return x.id === id; })[0];
        if (g) {
          var y = g.nodes[0].parentNode.getBoundingClientRect().top
            + window.scrollY - 110;
          window.scrollTo({ top: y });
        }
      }
    });
  }

  // Group-header icons. mdBook 0.5 renders the nav inline (the toc iframe
  // exists only under noscript), so style both wherever they live.
  function tocIcons() {
    var scope = function (doc) {
      (doc || document).querySelectorAll("li.part-title").forEach(function (li) {
        if (li.hasAttribute("data-skicon")) return;
        var t = li.textContent.toLowerCase();
        li.setAttribute("data-skicon",
          t.indexOf("extractor") >= 0 ? "target" :
          t.indexOf("reference") >= 0 ? "extlink" : "book");
      });
    };
    scope();
    var frame = document.querySelector(".sidebar-iframe-outer");
    if (frame) {
      frame.addEventListener("load", function () {
        try { scope(frame.contentDocument); } catch (e) {}
      });
    }
  }

  // Theme picker: Auto/Light only plus Coal relabeled Dark (the theme the
  // canon overrides hang on). book.js snapshots its ids before this runs,
  // so a stale saved theme (rust/navy/ayu) is cleared here too.
  function themes() {
    var list = document.getElementById("mdbook-theme-list");
    if (!list) return;
    var keep = { "mdbook-theme-default_theme": 0, "mdbook-theme-light": 0, "mdbook-theme-coal": "Dark" };
    list.querySelectorAll("button.theme").forEach(function (b) {
      if (!keep.hasOwnProperty(b.id)) b.remove();
      else if (keep[b.id]) b.textContent = keep[b.id];
    });
    var saved = null;
    try { saved = localStorage.getItem("mdbook-theme"); } catch (e) {}
    if (saved !== null && saved !== "light" && saved !== "coal") {
      try { localStorage.removeItem("mdbook-theme"); } catch (e) {}
      // book.js already applied the stale theme this load; re-run its handler
      var auto = document.getElementById("mdbook-theme-default_theme");
      if (auto) auto.click();
    }
  }

  // Favicon: the brand tile. mdBook's book.js swaps its own icon in after
  // DOM ready, so hold ours with a head observer instead of racing it.
  function favicon() {
    var href = rootPrefix() + "mark-16.svg";
    var link = document.querySelector('link[rel~="icon"]');
    if (!link) {
      link = document.createElement("link");
      link.rel = "icon";
      document.head.appendChild(link);
    }
    if (link.getAttribute("href") !== href) {
      link.type = "image/svg+xml";
      link.href = href;
    }
  }

  function start() { wordmark(); favicon(); tabs(); tocIcons(); themes(); }
  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", start);
  } else start();
  // mdBook fills the nav tree with its own script; paint icons when it lands
  setTimeout(tocIcons, 400);
  var sb = document.getElementById("mdbook-sidebar");
  if (sb && window.MutationObserver) {
    new MutationObserver(tocIcons).observe(sb, {childList: true, subtree: true});
  }
  if (window.MutationObserver) {
    new MutationObserver(function () { favicon(); })
      .observe(document.head, {childList: true, subtree: true,
                               attributeFilter: ["href", "rel"]});
  }
})();
