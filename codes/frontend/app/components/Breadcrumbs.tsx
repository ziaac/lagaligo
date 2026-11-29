import { Link } from "react-router";
import { useT } from "~/i18n/context";

type Item = { label: string; to?: string };

export function Breadcrumbs({ items }: { items: Item[] }) {
  const t = useT();
  return (
    <nav className="breadcrumbs" aria-label={t("nav.breadcrumb")}>
      <ol>
        {items.map((item, index) => (
          <li key={item.label} aria-current={index === items.length - 1 ? "page" : undefined}>
            {item.to ? <Link to={item.to}>{item.label}</Link> : item.label}
          </li>
        ))}
      </ol>
    </nav>
  );
}