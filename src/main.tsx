import React from "react";
import ReactDOM from "react-dom/client";
import { AppErrorBoundary } from "@/components/error/app-error-boundary";
import App from "./App";
import "./index.css";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <AppErrorBoundary>
      <App />
    </AppErrorBoundary>
  </React.StrictMode>,
);
