// Clicking 'Play online' opens the game on its own page, in a new tab
document.addEventListener(
  "click",
  function (event) {
    var link = event.target.closest("a");
    if (link && link.href.endsWith("/web/index.html")) {
      event.preventDefault();
      event.stopPropagation();
      window.open(link.href, "_blank");
    }
  },
  true
);
