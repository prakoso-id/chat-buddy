import { useCallback } from "react";
import { useChatStore } from "./store/chat";
import { useTauriEvents } from "./hooks/useTauriEvents";
import { startCapture, stopCapture, sendToLlm } from "./hooks/useTauriCommands";
import ChatWindow from "./components/ChatWindow";
import VadIndicator from "./components/VadIndicator";
import SourceSelector from "./components/SourceSelector";

export default function App() {
  useTauriEvents();
  const isListening = useChatStore((s) => s.isListening);
  const status = useChatStore((s) => s.status);
  const streamingId = useChatStore((s) => s.streamingId);
  const setStreamingId = useChatStore((s) => s.setStreamingId);
  const addMessage = useChatStore((s) => s.addMessage);
  const error = useChatStore((s) => s.error);
  const alwaysOnTop = useChatStore((s) => s.alwaysOnTop);
  const setAlwaysOnTop = useChatStore((s) => s.setAlwaysOnTop);

  const onMicToggle = useCallback(async () => {
    try {
      if (isListening) {
        await stopCapture();
      } else {
        await startCapture();
      }
    } catch (e) {
      useChatStore.getState().setError(String(e));
    }
  }, [isListening]);

  const onSend = useCallback(async () => {
    // gather latest user transcript(s) → send to LLM; open assistant bubble for streaming
    const state = useChatStore.getState();
    const lastUser = [...state.messages].reverse().find((m) => m.role === "user");
    if (!lastUser || state.streamingId) return;
    const id = addMessage("assistant", "");
    setStreamingId(id);
    try {
      await sendToLlm(lastUser.content);
    } catch (e) {
      setStreamingId(null);
      useChatStore.getState().setError(String(e));
    }
  }, [addMessage, setStreamingId]);

  return (
    <div className="flex h-screen w-screen flex-col bg-gray-900 text-white">
      {/* Header */}
      <header className="flex items-center justify-between border-b border-gray-800 px-3 py-2">
        <div className="flex items-center gap-2">
          <h1 className="text-sm font-semibold">Chat Buddy</h1>
          <VadIndicator />
        </div>
        <div className="flex items-center gap-2">
          <SourceSelector />
          <button
            onClick={() => setAlwaysOnTop(!alwaysOnTop)}
            className={`rounded px-2 py-1 text-xs ${
              alwaysOnTop
                ? "bg-blue-600 text-white"
                : "bg-gray-800 text-gray-400"
            }`}
            title="Always on top"
          >
            {alwaysOnTop ? "📌 Pin" : "Pin"}
          </button>
        </div>
      </header>

      {/* Messages */}
      <ChatWindow />

      {/* Error toast */}
      {error && (
        <div className="mx-3 mb-1 rounded bg-red-900/60 px-2 py-1 text-xs text-red-200">
          {error}
        </div>
      )}

      {/* Footer controls */}
      <footer className="flex items-center gap-2 border-t border-gray-800 px-3 py-2">
        <button
          onClick={onMicToggle}
          className={`flex-1 rounded px-3 py-1.5 text-sm font-medium ${
            isListening ? "bg-red-600" : "bg-blue-600"
          }`}
        >
          {isListening ? "⏹ Stop" : "🎙 Mic"}
        </button>
        <button
          onClick={onSend}
          disabled={status === "processing" || !!streamingId}
          className="flex-1 rounded bg-gray-700 px-3 py-1.5 text-sm font-medium disabled:opacity-40"
        >
          Send
        </button>
      </footer>
    </div>
  );
}