import { useEffect, useRef } from "react";
import { useChatStore } from "../store/chat";
import MessageBubble from "./MessageBubble";

export default function ChatWindow() {
  const messages = useChatStore((s) => s.messages);
  const streamingId = useChatStore((s) => s.streamingId);
  const bottomRef = useRef<HTMLDivElement>(null);

  // auto-scroll on new token / new message
  useEffect(() => {
    bottomRef.current?.scrollIntoView({ behavior: "auto" });
  }, [messages]);

  return (
    <div className="flex-1 overflow-y-auto px-3 py-2 space-y-2">
      {messages.length === 0 && (
        <div className="flex h-full items-center justify-center text-sm text-gray-500">
          Listening… press the mic button to start.
        </div>
      )}
      {messages.map((m) => (
        <MessageBubble key={m.id} message={m} streaming={m.id === streamingId} />
      ))}
      <div ref={bottomRef} />
    </div>
  );
}