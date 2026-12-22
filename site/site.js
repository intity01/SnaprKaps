// Language switch and download links. No analytics, no cookies.

// While a link is empty, its button says "coming soon".
const DOWNLOADS = {
  store: "",
  setup: "https://github.com/intity01/SnaprKaps/releases/latest",
};

const root = document.documentElement;
const buttons = document.querySelectorAll("[data-set-lang]");

function setLanguage(lang) {
  root.dataset.lang = lang;
  root.lang = lang;
  buttons.forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.setLang === lang)));
}

function savedLanguage() {
  try { return localStorage.getItem("snaprkaps-lang"); } catch { return null; }
}

const asked = new URLSearchParams(location.search).get("lang");
const preferred = navigator.language.toLowerCase().startsWith("th") ? "th" : "en";
setLanguage([asked, savedLanguage(), preferred].find((l) => l === "en" || l === "th"));

buttons.forEach((b) => b.addEventListener("click", () => {
  setLanguage(b.dataset.setLang);
  try { localStorage.setItem("snaprkaps-lang", b.dataset.setLang); } catch { /* private window */ }
}));

document.querySelectorAll("[data-download]").forEach((link) => {
  const url = DOWNLOADS[link.dataset.download];
  if (!url) return;
  link.href = url;
  link.removeAttribute("aria-disabled");
  link.innerHTML = link.dataset.download === "store"
    ? '<span lang="en">Get it from Microsoft Store</span><span lang="th">ดาวน์โหลดจาก Microsoft Store</span>'
    : '<span lang="en">Setup.exe on GitHub</span><span lang="th">Setup.exe บน GitHub</span>';
});
