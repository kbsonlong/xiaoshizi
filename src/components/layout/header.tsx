import { format } from "date-fns";

export function Header() {
  return (
    <header className="mb-6 flex flex-col gap-3 rounded-3xl border border-border/70 bg-white/65 px-5 py-4 backdrop-blur md:flex-row md:items-center md:justify-between">
      <div>
        <p className="text-sm text-muted-foreground">欢迎回来</p>
        <h2 className="text-2xl font-bold text-foreground">今天也记一笔清楚账</h2>
      </div>
      <div className="rounded-2xl bg-secondary px-4 py-2 text-sm font-medium text-secondary-foreground">
        {format(new Date(), "yyyy-MM-dd")}
      </div>
    </header>
  );
}
