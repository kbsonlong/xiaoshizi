export type Category = {
  id: number;
  name: string;
  kind: "expense" | "income";
  color: string | null;
  createdAt: string;
};
