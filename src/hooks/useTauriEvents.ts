import { useEffect, useRef } from "react";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { useChatStore } from "../store/chat";
import type {
  TranscriptPayload,
  LlmTokenPayload,
  LlmEndPayload,
  VadStatusPayload,
  ErrorPayload,
} from "../lib/types";

// CONTRACT.md §2 — subscribe to backend events, drive the store.
// Returns nothing; side-effects only. No-op outside Tauri runtime (listen rejects).

export function useTauriEvents(): void {
  const {
    addMessage,
    appendToken,
    setStatus,
    setListening,
    setError,
    streamingId,
    setStreamingId,
  } = useChatStore();

  // keep latest streamingId in a ref so once-created listeners can read it
  const streamingIdRef = useRef<string | null>(streamingId);
  streamingIdRef.current = streamingId;

  useEffect(() => {
    let unlisteners: UnlistenFn[] = [];
    let mounted = true;

    (async () => {
      try {
        unlisteners.push(
          await listen<TranscriptPayload>("transcript", (e) => {
            if (!mounted) return;
            const { text, is_final } = e.payload;
            // interim transcripts surface as a transient "user" bubble;
            // final transcripts replace as a committed user message.
            if (is_final) {
              addMessage("user", text, useChatStore.getState().source);
            }
          }),
        );

        unlisteners.push(
          await listen<LlmTokenPayload>("llm_token", (e) => {
            if (!mounted) return;
            const id = streamingIdRef.current;
            if (id) appendToken(id, e.payload.token);
          }),
        );

        unlisteners.push(
          await listen<LlmEndPayload>("llm_end", (e) => {
            if (!mounted) return;
            const { reason, error } = e.payload;
            if (reason === "error" && error) setError(error);
            setStreamingId(null);
          }),
        );

        unlisteners.push(
          await listen<VadStatusPayload>("vad_status", (e) => {
            if (!mounted) return;
            setStatus(e.payload.status);
            setListening(e.payload.status === "listening");
          }),
        );

        unlisteners.push(
          await listen<ErrorPayload>("error", (e) => {
            if (!mounted) return;
            setError(e.payload.message);
          }),
        );
      } catch {
        // not in tauri runtime (vite dev / build preview) — ignore
      }
    })();

    return () => {
      mounted = false;
      unlisteners.forEach((u) => {
        try {
          u();
        } catch {
          // ignore
        }
      });
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
}