const invoke = window.__TAURI_INTERNALS__.invoke;

async function loadRSS() {
  try {
    const json = await invoke("get_rss_url", {
      url: "https://techradar.com/feeds.xml"
    });
    console.log(json);
  } catch (err) {
    console.error(err);
  }
}

window.addEventListener("DOMContentLoaded", () => {
  const testingButton = document.getElementById("rss_testing");
  if (testingButton) {
    testingButton.addEventListener("click", (e) => {
      e.preventDefault();
      loadRSS();
    });
  }
});