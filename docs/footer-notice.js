// Appends the affiliation notice to the bottom of every page and drops
// the prev/next navigation nodes.
(function () {
  function stripNav() {
    document
      .querySelectorAll(".nav-wrapper, .nav-wide-wrapper")
      .forEach(function (n) { n.remove(); });
  }
  function add() {
    var m = document.querySelector("main");
    if (!m || m.querySelector(".sk-notice")) return;
    var hr = document.createElement("hr");
    var p = document.createElement("p");
    p.className = "sk-notice";
    p.style.cssText = "font-size:0.8em;opacity:0.7";
    p.textContent =
      "Independent tool. Not affiliated with or endorsed by Interactive Brokers LLC.";
    m.appendChild(hr);
    m.appendChild(p);
  }
  function onReady() {
    add();
    stripNav();
  }
  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", onReady);
  } else {
    onReady();
  }
})();
