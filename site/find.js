const find = document.getElementById("find");
find.addEventListener("input", () => {
  const words = find.value.toLowerCase().split(/\s+/).filter(Boolean);
  let any = false;
  for (const group of document.querySelectorAll(".group")) {
    const title = group.querySelector("h3").textContent.toLowerCase();
    let shown = false;
    for (const card of group.querySelectorAll(".card")) {
      const fits = words.every((w) => (card.dataset.find + " " + title).includes(w));
      card.hidden = !fits;
      shown ||= fits;
    }
    group.hidden = !shown;
    any ||= shown;
  }
  document.getElementById("none").hidden = any;
});
