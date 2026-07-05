import { useChatStore } from "../store/chat";
import type { VADStatus } from "../lib/types";

const dot: Record<VADStatus, string> = {
  idle: "bg-gray-500",
  listening: "bg-blue-500 pulse-blue",
  processing: "bg-yellow-500",
};

export default function VadIndicator() {
  const status = useChatStore((s) => s.status);
  return (
    <div className="flex items-center gap-1.5" title={`VAD: ${status}`}>
      <span className={`inline-block h-2.5 w-2.5 rounded-full ${dot[status]}`} />
      <span className="text-xs capitalize text-gray-400">{status}</span>
    </div>
  );
}