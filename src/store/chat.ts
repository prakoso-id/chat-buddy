import { create } from "zustand";
import type { Message, MessageRole, AudioSource, VADStatus } from "../lib/types";

const uid = (): string =>
  (globalThis.crypto?.randomUUID?.() ??
    `id-${Date.now()}-${Math.random().toString(36).slice(2)}`);

interface ChatState {
  messages: Message[];
  status: VADStatus;
  isListening: boolean;
  source: AudioSource;
  alwaysOnTop: boolean;
  error: string | null;
  streamingId: string | null;

  addMessage: (role: MessageRole, content: string, source?: AudioSource) => string;
  appendToken: (id: string, token: string) => void;
  setStatus: (status: VADStatus) => void;
  setListening: (v: boolean) => void;
  setSource: (s: AudioSource) => void;
  setAlwaysOnTop: (v: boolean) => void;
  setError: (e: string | null) => void;
  setStreamingId: (id: string | null) => void;
}

export const useChatStore = create<ChatState>((set) => ({
  messages: [],
  status: "idle",
  isListening: false,
  source: "mic",
  alwaysOnTop: true,
  error: null,
  streamingId: null,

  addMessage: (role, content, source) => {
    const id = uid();
    const msg: Message = {
      id,
      role,
      content,
      timestamp: Date.now(),
      source,
    };
    set((s) => ({ messages: [...s.messages, msg] }));
    return id;
  },

  appendToken: (id, token) =>
    set((s) => ({
      messages: s.messages.map((m) =>
        m.id === id ? { ...m, content: m.content + token } : m,
      ),
    })),

  setStatus: (status) => set({ status }),
  setListening: (isListening) => set({ isListening }),
  setSource: (source) => set({ source }),
  setAlwaysOnTop: (alwaysOnTop) => set({ alwaysOnTop }),
  setError: (error) => set({ error }),
  setStreamingId: (streamingId) => set({ streamingId }),
}));