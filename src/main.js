import { invoke } from "@tauri-apps/api/core";

window.addEventListener("DOMContentLoaded", () => {
  const ascii = document.getElementById("ascii");

  ascii.addEventListener("click", () => {
    activeAscii();
  });


  function activeAscii() {
    ascii.classList.add("active");

    ascii.addEventListener("animationend", async () => {
      ascii.classList.remove("active");
      await invoke("open_terminal");
    }, { once: true });
  }
});