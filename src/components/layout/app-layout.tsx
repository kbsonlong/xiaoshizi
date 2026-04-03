import { Outlet } from "react-router-dom";
import { Header } from "@/components/layout/header";
import { Sidebar } from "@/components/layout/sidebar";

export function AppLayout() {
  return (
    <div className="min-h-screen bg-transparent text-foreground lg:grid lg:grid-cols-[18rem_minmax(0,1fr)]">
      <Sidebar />
      <div className="p-4 md:p-6">
        <Header />
        <main>
          <Outlet />
        </main>
      </div>
    </div>
  );
}
