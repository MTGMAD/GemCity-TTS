#!/usr/bin/env python3
"""Persistent CPU-only JSON-lines worker for Chatterbox-Nano (110M)."""

import inspect
import json
import os
import sys
import traceback
import wave


def write_wav_pcm16(path: str, samples, sample_rate: int) -> None:
    import numpy as np

    arr = np.asarray(samples, dtype=np.float32)
    if arr.ndim > 1:
        arr = arr.mean(axis=0) if arr.shape[0] <= 4 else arr.reshape(-1)
    arr = arr.reshape(-1)
    if arr.size == 0:
        raise RuntimeError("Chatterbox-Nano returned empty audio")
    arr = np.clip(arr, -1.0, 1.0)
    pcm16 = (arr * 32767.0).astype(np.int16)
    with wave.open(path, "wb") as wf:
        wf.setnchannels(1)
        wf.setsampwidth(2)
        wf.setframerate(int(sample_rate))
        wf.writeframes(pcm16.tobytes())


def load_chatterbox_cpu():
    # Prefer Chatterbox-Nano (110M, ~3x RT on 8 CPU cores) with paralinguistic tags
    try:
        from chatterbox.tts_turbo import ChatterboxTurboTTS

        sig = inspect.signature(ChatterboxTurboTTS.from_pretrained)
        if "nano" in sig.parameters:
            return ChatterboxTurboTTS.from_pretrained(device="cpu", nano=True), True
        return ChatterboxTurboTTS.from_pretrained(device="cpu"), True
    except Exception:
        from chatterbox.tts import ChatterboxTTS

        return ChatterboxTTS.from_pretrained(device="cpu"), False


def main() -> None:
    model = None
    is_turbo_nano = False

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

            threads = max(1, int(req.get("threads", 4)))
            torch.set_num_threads(threads)

            hf_token = req.get("hf_token")
            if hf_token:
                os.environ["HF_TOKEN"] = str(hf_token)
                os.environ["HUGGING_FACE_HUB_TOKEN"] = str(hf_token)

            if model is None:
                model, is_turbo_nano = load_chatterbox_cpu()

            text = str(req.get("text", "")).strip()
            if not text:
                raise RuntimeError("Empty synthesis text")

            ref_path = req.get("reference_audio_path")
            exaggeration = req.get("exaggeration")

            gen_sig = inspect.signature(model.generate)
            kwargs = {}
            if ref_path and "audio_prompt_path" in gen_sig.parameters:
                kwargs["audio_prompt_path"] = str(ref_path)
            if exaggeration is not None and "exaggeration" in gen_sig.parameters:
                kwargs["exaggeration"] = float(exaggeration)

            try:
                wav = model.generate(text, **kwargs)
            except Exception as gen_err:
                if is_turbo_nano and not ref_path and (
                    "audio_prompt_path" in str(gen_err)
                    or "conds" in str(gen_err).lower()
                    or "prompt" in str(gen_err).lower()
                ):
                    raise RuntimeError(
                        "Chatterbox-Nano requires a ~5-10s reference voice WAV clip — "
                        "click 'Choose Clip' under Reference Voice in the TTS Studio sidebar."
                    ) from gen_err
                raise

            samples = wav.detach().cpu().float().numpy()
            sr = int(getattr(model, "sr", 24000))
            out_wav = str(req["out_wav"])
            write_wav_pcm16(out_wav, samples, sr)

            sys.stdout.write(
                json.dumps({"ok": True, "wav_path": out_wav, "sample_rate": sr}) + "\n"
            )
            sys.stdout.flush()
        except Exception as exc:
            sys.stderr.write(traceback.format_exc() + "\n")
            sys.stderr.flush()
            sys.stdout.write(json.dumps({"ok": False, "error": f"{exc}"}) + "\n")
            sys.stdout.flush()


if __name__ == "__main__":
    main()
