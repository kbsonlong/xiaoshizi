import { Outlet } from "react-router-dom";
import { Header } from "@/components/layout/header";
import { MobileTabBar } from "@/components/layout/mobile-tab-bar";
import { Sidebar } from "@/components/layout/sidebar";

export function AppLayout() {
  return (
    <div className="min-h-screen bg-transparent text-foreground md:grid md:grid-cols-[18rem_minmax(0,1fr)]">
      <Sidebar className="hidden md:flex" />
      <div className="p-4 pb-20 md:p-6 md:pb-6">
        <Header />
        <main>
          <Outlet />
        </main>
      </div>
      <MobileTabBar />
    </div>
  );
}
