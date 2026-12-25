// 列表/详情的标签与徽章样式
export const newsBadge = {
  release: { cls: "bg-orange-500/10 text-orange-600 dark:text-orange-400", label: "版本发布" },
  eco: { cls: "bg-emerald-500/10 text-emerald-600 dark:text-emerald-400", label: "生态" },
  security: { cls: "bg-orange-500/10 text-orange-600 dark:text-orange-400", label: "安全" },
  community: { cls: "bg-blue-500/10 text-blue-600 dark:text-blue-400", label: "社区" },
};

export const statusBadge = {
  open: { cls: "bg-emerald-500/10 text-emerald-600 dark:text-emerald-400", label: "报名中" },
  tbd: { cls: "bg-blue-500/10 text-blue-600 dark:text-blue-400", label: "详情待定" },
};

export const modeLabel = (e) => (e.mode === "online" ? "线上" : `线下 · ${e.place}`);

export const modeBadge = (e) =>
  e.mode === "online"
    ? "bg-blue-500/10 text-blue-600 dark:text-blue-400"
    : "bg-orange-500/10 text-orange-600 dark:text-orange-400";

export const jobModeLabel = (m) =>
  m === "remote" ? "远程" : m === "hybrid" ? "混合办公" : "现场办公";

export const jobModeBadge = (m) =>
  m === "remote"
    ? "bg-emerald-500/10 text-emerald-600 dark:text-emerald-400"
    : m === "hybrid"
      ? "bg-blue-500/10 text-blue-600 dark:text-blue-400"
      : "bg-orange-500/10 text-orange-600 dark:text-orange-400";

export const tagCls = {
  orange: "bg-orange-500/10 text-orange-600 dark:text-orange-400",
  blue: "bg-blue-500/10 text-blue-600 dark:text-blue-400",
  green: "bg-emerald-500/10 text-emerald-600 dark:text-emerald-400",
  purple: "bg-purple-500/10 text-purple-600 dark:text-purple-400",
};
