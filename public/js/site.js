/* Progressive enhancement only — every interaction here has a plain
   link/no-JS fallback. ~1 KB, zero dependencies. */
(function () {
  "use strict";

  var root = document.documentElement;
  var toggle = document.getElementById("theme-toggle");
  if (toggle) {
    toggle.addEventListener("click", function () {
      var next = root.dataset.theme === "light" ? "dark" : "light";
      root.dataset.theme = next;
      localStorage.setItem("theme", next);
    });
  }

  var filters = document.getElementById("filters");
  var work = document.getElementById("work");
  if (!filters || !work || !window.fetch) return;

  var pills = Array.prototype.slice.call(filters.querySelectorAll(".pill"));

  function setGrid(html) {
    var doc = new DOMParser().parseFromString(html, "text/html");
    var next = doc.getElementById("project-grid");
    var current = document.getElementById("project-grid");
    if (next && current) current.replaceWith(next);
  }

  filters.addEventListener("click", function (event) {
    var pill = event.target.closest(".pill");
    if (!pill) return;
    var href = pill.getAttribute("href") || "";
    var query = href.slice(href.indexOf("?") + 1);
    if (!query) return;

    event.preventDefault();
    fetch("/partials/projects?" + query, { headers: { "Accept": "text/html" } })
      .then(function (response) { return response.ok ? response.text() : null; })
      .then(function (html) {
        if (html === null) return;
        setGrid(html);
        pills.forEach(function (p) { p.classList.toggle("pill--active", p === pill); });
        history.pushState({ category: query }, "", href);
      })
      .catch(function () {
        window.location.href = href; /* network hiccup? fall back to a real navigation */
      });
  });
})();