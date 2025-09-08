import { useEffect, useRef } from "react";
import { Terminal } from "xterm";
import "xterm/css/xterm.css";

export default function Home() {
  const termRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (termRef.current) {
      const term = new Terminal({
        cursorBlink: true,
        theme: {
          background: "#0f0f0f",
          foreground: "#f5f5f5"
        }
      });
      term.open(termRef.current);
      term.writeln("🚀 Connected to your selfhosted WASM backend");
      term.writeln("$ ");

      // TODO: wire terminal input to backend API
      term.onKey(e => {
        const input = e.key;
        if (input.charCodeAt(0) === 13) { // Enter
          term.writeln("");
          term.writeln("Backend exec stub...");
          term.writeln("$ ");
        } else {
          term.write(input);
        }
      });
    }
  }, []);

  return (
    <main className="h-screen w-screen flex items-center justify-center bg-zinc-950 text-white">
      <div className="rounded-2xl shadow-lg overflow-hidden w-3/4 h-3/4">
        <div ref={termRef} className="w-full h-full" />
      </div>
    </main>
  );
}
