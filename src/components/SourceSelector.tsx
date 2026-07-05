import { useChatStore } from "../store/chat";
import type { AudioSource } from "../lib/types";

const sources: AudioSource[] = ["mic", "system", "both"];

export default function SourceSelector() {
  const source = useChatStore((s) => s.source);
  const setSource = useChatStore((s) => s.setSource);
  return (
    <select
      value={source}
      onChange={(e) => setSource(e.target.value as AudioSource)}
      className="rounded border border-gray-700 bg-gray-800 px-2 py-1 text-xs text-white"
      title="Audio source"
    >
      {sources.map((s) => (
        <option key={s} value={s}>
          {s[0].toUpperCase() + s.slice(1)}
        </option>
      ))}
    </select>
  );
}