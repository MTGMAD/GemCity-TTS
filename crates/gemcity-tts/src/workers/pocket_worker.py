#!/usr/bin/env python3
"""Persistent CPU-only JSON-lines worker for Kyutai Pocket TTS (100M)."""

import json
import os
import sys
import traceback
import wave


def write_wav_pcm16(path: str, samples, sample_rate: int) -> None:
    import numpy as np

    arr = np.asarray(samples, dtype=np.float32).reshape(-1)
    if arr.size == 0:
        raise RuntimeError("Pocket TTS returned empty audio")
    arr = np.clip(arr, -1.0, 1.0)
    pcm16 = (arr * 32767.0).astype(np.int16)
    with wave.open(path, "wb") as wf:
        wf.setnchannels(1)
        wf.setsampwidth(2)
        wf.setframerate(int(sample_rate))
        wf.writeframes(pcm16.tobytes())


def main() -> None:
    model = None
    voice_cache = {}
    loaded_lang = None

    for raw_line in sys.stdin:
        line = raw_line.strip()
        if not line:
            continue

        try:
            req = json.loads(line)
        except Exception as exc:
            sys.stdout.write(json.dumps({"ok": False, "error": f"invalid json: {exc}"}) + "\n")
            sys.stdout.flush()
            continue

        cmd = req.get("cmd")
        if cmd == "ping":
            sys.stdout.write(json.dumps({"ok": True}) + "\n")
            sys.stdout.flush()
            continue

        if cmd == "shutdown":
            sys.stdout.write(json.dumps({"ok": True}) + "\n")
            sys.stdout.flush()
            break

        if cmd != "synthesize":
            sys.stdout.write(json.dumps({"ok": False, "error": f"unknown cmd: {cmd}"}) + "\n")
            sys.stdout.flush()
            continue

        try:
            import torch
            from pocket_tts import TTSModel

            threads = max(1, int(req.get("threads", 2)))
            torch.set_num_threads(threads)

            hf_token = req.get("hf_token")
            if hf_token:
                os.environ["HF_TOKEN"] = str(hf_token)
                os.environ["HUGGING_FACE_HUB_TOKEN"] = str(hf_token)

            lang = req.get("language") or "english"
            if lang == "en":
                lang = "english"
            elif lang == "fr":
                lang = "french"
            elif lang == "de":
                lang = "german"
            elif lang == "es":
                lang = "spanish"
            elif lang == "it":
                lang = "italian"
            elif lang == "pt":
                lang = "portuguese"
            elif lang == "nl":
                lang = "dutch"

            if model is None or loaded_lang != lang:
                try:
                    model = TTSModel.load_model(language=lang)
                except TypeError:
                    model = TTSModel.load_model()
                loaded_lang = lang
                voice_cache.clear()

            ref_path = req.get("reference_audio_path")
            voice_id = (req.get("voice_id") or "alba").strip() or "alba"
            prompt_key = ref_path if ref_path else voice_id

            if prompt_key not in voice_cache:
                voice_cache[prompt_key] = model.get_state_for_audio_prompt(prompt_key)

            voice_state = voice_cache[prompt_key]
            text = str(req.get("text", "")).strip()
            if not text:
                raise RuntimeError("Empty synthesis text")

            audio_tensor = model.generate_audio(voice_state, text)
            samples = audio_tensor.detach().cpu().float().numpy()
            sr = int(getattr(model, "sample_rate", 24000))
            out_wav = str(req["out_wav"])
            write_wav_pcm16(out_wav, samples, sr)

            sys.stdout.write(
                json.dumps({"ok": True, "wav_path": out_wav, "sample_rate": sr}) + "\n"
            )
            sys.stdout.flush()
        except Exception as exc:
            err_msg = f"{exc}"
            if "401" in err_msg or "403" in err_msg or "gated" in err_msg.lower():
                err_msg = (
                    f"{err_msg} — For voice cloning with kyutai/pocket-tts, accept the model terms "
                    "on Hugging Face and paste your HF token in Settings -> TTS Engines & Models."
                )
            sys.stderr.write(traceback.format_exc() + "\n")
            sys.stderr.flush()
            sys.stdout.write(json.dumps({"ok": False, "error": err_msg}) + "\n")
            sys.stdout.flush()


if __name__ == "__main__":
    main()
