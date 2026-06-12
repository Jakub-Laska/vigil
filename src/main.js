import { invoke } from "@tauri-apps/api/core";

window.addEventListener("DOMContentLoaded", () => {
  const cat = document.getElementById("cat");

  cat.addEventListener("click", async () => {
    await invoke("open_terminal");
  });
});