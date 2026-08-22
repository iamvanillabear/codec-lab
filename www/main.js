import init, {
  toBase64,
  fromBase64,
  toHex,
  fromHex,
  urlEncode,
  urlDecode,
  sha256Hex,
  md5Hex,
  generateUuidV4,
} from "./pkg/codec_lab.js";

const CODECS = {
  base64: { encode: toBase64, decode: fromBase64 },
  hex: { encode: toHex, decode: fromHex },
  url: { encode: urlEncode, decode: urlDecode },
};

function wireCodecCard(card) {
  const codec = CODECS[card.dataset.codec];
  const textInput = card.querySelector(".text-input");
  const encodedInput = card.querySelector(".encoded-input");
  const errorEl = card.querySelector(".error");

  const showError = (message) => {
    if (message) {
      errorEl.textContent = message;
      errorEl.hidden = false;
    } else {
      errorEl.hidden = true;
    }
  };

  textInput.addEventListener("input", () => {
    showError(null);
    encodedInput.value = codec.encode(textInput.value);
  });

  encodedInput.addEventListener("input", () => {
    if (encodedInput.value === "") {
      showError(null);
      textInput.value = "";
      return;
    }
    try {
      textInput.value = codec.decode(encodedInput.value);
      showError(null);
    } catch (err) {
      showError(typeof err === "string" ? err : "Invalid input");
    }
  });
}

function wireHashCard() {
  const input = document.getElementById("hash-input");
  const sha256Out = document.getElementById("sha256-output");
  const md5Out = document.getElementById("md5-output");

  input.addEventListener("input", () => {
    sha256Out.textContent = sha256Hex(input.value);
    md5Out.textContent = md5Hex(input.value);
  });

  // Populate initial (empty-string) hashes so the cards aren't blank on load.
  sha256Out.textContent = sha256Hex(input.value);
  md5Out.textContent = md5Hex(input.value);
}

function wireUuidCard() {
  const output = document.getElementById("uuid-output");
  const button = document.getElementById("generate-uuid-btn");
  button.addEventListener("click", () => {
    output.textContent = generateUuidV4();
  });
}

function wireCopyButtons() {
  document.querySelectorAll(".copy-btn").forEach((button) => {
    button.addEventListener("click", async () => {
      const target = document.getElementById(button.dataset.target);
      const value = target.tagName === "CODE" ? target.textContent : target.value;
      if (!value) return;
      try {
        await navigator.clipboard.writeText(value);
        const original = button.textContent;
        button.textContent = "Copied!";
        setTimeout(() => {
          button.textContent = original;
        }, 1200);
      } catch {
        // Clipboard API might not be available (e.g. non-https), so just ignore it.
      }
    });
  });
}

async function main() {
  await init();
  document.querySelectorAll(".card[data-codec]").forEach(wireCodecCard);
  wireHashCard();
  wireUuidCard();
  wireCopyButtons();
}

main();
