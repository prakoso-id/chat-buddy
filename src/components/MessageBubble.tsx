import type { Message } from "../lib/types";

const roleStyles: Record<Message["role"], string> = {
  user: "bg-blue-900/40 border-blue-700",
  assistant: "bg-gray-800 border-gray-700",
  system: "bg-yellow-900/30 border-yellow-700",
};

const roleLabel: Record<Message["role"], string> = {
  user: "You",
  assistant: "AI",
  system: "System",
};

export default function MessageBubble({
  message,
  streaming,
}: {
  message: Message;
  streaming?: boolean;
}) {
  return (
    <div className={`rounded-lg border px-3 py-2 ${roleStyles[message.role]}`}>
      <div className="mb-0.5 text-[10px] font-semibold uppercase tracking-wide opacity-60">
        {roleLabel[message.role]}
      </div>
      <div
        className={`whitespace-pre-wrap break-words text-sm ${
          streaming ? "stream-cursor" : ""
        }`}
      >
        {message.content}
      </div>
    </div>
  );
}