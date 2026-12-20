import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// SPA estática (ADR 0012): sem servidor Node.js em produção.
export default defineConfig({
  plugins: [react()],
});
