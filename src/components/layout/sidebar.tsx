import { NavLink } from "react-router-dom";
import { cn } from "@/lib/utils/cn";

const navItems = [
  { to: "/", label: "总览" },
  { to: "/transactions", label: "交易记录" },
  { to: "/statistics", label: "统计分析" },
  { to: "/settings", label: "设置" },
];

type SidebarProps = {
  className?: string;
  onNavigate?: () => void;
};

export function Sidebar({ className, onNavigate }: SidebarProps) {
  return (
    <aside
      className={cn(
        "flex w-72 flex-col border-r border-border/70 bg-white/70 px-5 py-6 backdrop-blur",
        className,
      )}
    >
      <div className="rounded-3xl bg-gradient-to-br from-primary/90 to-orange-300 p-5 text-primary-foreground shadow-card">
        <p className="text-sm uppercase tracking-[0.25em] text-primary-foreground/80">
          XiaoShiZi
        </p>
        <h1 className="mt-3 text-2xl font-bold">小柿子记账</h1>
        <p className="mt-2 text-sm text-primary-foreground/90">
          Tauri v2 桌面端 MVP
        </p>
      </div>

      <nav className="mt-8 space-y-2">
        {navItems.map((item) => (
          <NavLink
            key={item.to}
            to={item.to}
            end={item.to === "/"}
            onClick={onNavigate}
            className={({ isActive }) =>
              cn(
                "block rounded-2xl px-4 py-3 text-sm font-medium text-muted-foreground transition hover:bg-secondary hover:text-foreground",
                isActive && "bg-secondary text-foreground",
              )
            }
          >
            {item.label}
          </NavLink>
        ))}
      </nav>
    </aside>
  );
}
