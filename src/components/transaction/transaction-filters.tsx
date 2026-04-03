import { Input } from "@/components/ui/input";
import { Select } from "@/components/ui/select";
import type { Category, TransactionType } from "@/types";

export type TransactionFiltersValue = {
  query: string;
  type: "all" | TransactionType;
  category: "all" | string;
};

type TransactionFiltersProps = {
  categories: Category[];
  value: TransactionFiltersValue;
  onChange: (value: TransactionFiltersValue) => void;
};

export function TransactionFilters({
  categories,
  value,
  onChange,
}: TransactionFiltersProps) {
  return (
    <div className="grid gap-3 md:grid-cols-[1.4fr_0.8fr_0.8fr]">
      <Input
        placeholder="搜索名称、账户或备注"
        value={value.query}
        onChange={(event) =>
          onChange({
            ...value,
            query: event.currentTarget.value,
          })
        }
      />
      <Select
        value={value.type}
        onChange={(event) =>
          onChange({
            ...value,
            type: event.currentTarget.value as TransactionFiltersValue["type"],
            category:
              value.category !== "all" &&
              !categories.some(
                (category) =>
                  category.name === value.category &&
                  (event.currentTarget.value === "all" ||
                    category.kind === event.currentTarget.value),
              )
                ? "all"
                : value.category,
          })
        }
      >
        <option value="all">全部类型</option>
        <option value="expense">支出</option>
        <option value="income">收入</option>
      </Select>
      <Select
        value={value.category}
        onChange={(event) =>
          onChange({
            ...value,
            category: event.currentTarget.value,
          })
        }
      >
        <option value="all">全部分类</option>
        {categories
          .filter((category) => value.type === "all" || category.kind === value.type)
          .map((category) => (
            <option key={category.id} value={category.name}>
              {category.name}
            </option>
          ))}
      </Select>
    </div>
  );
}
