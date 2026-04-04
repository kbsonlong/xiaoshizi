import { NavLink } from "react-router-dom";
import { cn } from "@/lib/utils/cn";

const navItems = [
  { to: "/", label: "总览" },
  { to: "/transactions", label: "记录" },
  { to: "/statistics", label: "统计" },
  { to: "/settings", label: "设置" },
];

export function MobileTabBar() {
  return (
    <nav className="fixed bottom-0 left-0 right-0 z-[90] border-t border-border/70 bg-white/80 px-3 py-2 backdrop-blur md:hidden">
      <div className="mx-auto grid max-w-lg grid-cols-4 gap-2">
        {navItems.map((item) => (
          <NavLink
            key={item.to}
            to={item.to}
            end={item.to === "/"}
            className={({ isActive }) =>
              cn(
                "rounded-2xl px-3 py-2 text-center text-xs font-semibold text-muted-foreground transition",
                isActive && "bg-secondary text-foreground",
              )
            }
          >
            {item.label}
          </NavLink>
        ))}
      </div>
    </nav>
  );
}

