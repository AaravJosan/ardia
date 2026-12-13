import type { ViewContext } from "ardia/ui";
import { activate, active, activeChanged, open, list, closed } from "ardia/tabs";
import { Task } from "./task";

const plans = [
  {
    title: "Learn Rust",
    sources: [
      { label: "The Rust Book", url: "https://doc.rust-lang.org/book/" },
      { label: "Rust by Example", url: "https://doc.rust-lang.org/rust-by-example/" },
      { label: "Standard library", url: "https://doc.rust-lang.org/std/" },
    ],
  },
  {
    title: "Explore web layouts",
    sources: [
      { label: "CSS layout", url: "https://developer.mozilla.org/en-US/docs/Learn_web_development/Core/CSS_layout" },
      { label: "Grid", url: "https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Grid_layout" },
      { label: "Flexbox", url: "https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Flexible_box_layout" },
    ],
  },
];

const button = "px-3 py-1 text-xs rounded-lg bg-surface-hover hover:bg-surface cursor-pointer";

export default function Spaces(_props: {}, cx: ViewContext<{}>) {
  const tasks = cx.useRef<Task[]>([]);
  const [, refresh] = cx.useState(0);
  const render = () => refresh(n => n + 1);
  const wired = cx.useRef(false);
  if (!wired.current) {
    wired.current = true;
    closed.on(render);
    activeChanged.on(render);
  }

  const here = active();
  const visible = tasks.current.filter(task =>
    task.scope.windowId === here?.windowId && task.scope.profile === here.profile
  );
  const remaining = plans.filter(plan => !visible.some(task => task.plan === plan));

  return (
    <div class="flex flex-col size-full gap-3 p-3 text-foreground overflow-y-scroll">
      <div class="flex flex-row items-center justify-between">
        <div class="text-sm font-semibold">Research tasks</div>
        <div class="text-xs text-muted">{visible.filter(task => task.status === "Running").length + " running"}</div>
      </div>
      {visible.map(task => {
        const pages = task.available();
        const running = task.status === "Running";
        return (
          <div class="flex flex-col gap-2 p-3 rounded-xl bg-surface-hover shrink-0">
            <div class="flex flex-col gap-1 cursor-pointer" onClick={() => {
              task.collapsed = !task.collapsed;
              render();
            }}>
              <div class="text-sm font-semibold">{(task.collapsed ? "▸  " : "▾  ") + task.plan.title}</div>
              <div class={running ? "text-xs text-foreground font-medium" : "text-xs text-muted"}>
                {(pages.length === 0 && task.opened && !running ? "Tabs closed" : task.status) + "  ·  " + task.opened + " of " + task.plan.sources.length + " opened"}
              </div>
            </div>
            {!task.collapsed && (
              <div class="flex flex-col gap-2">
                {pages.map(page => (
                  <div class="text-sm px-2 py-1 cursor-pointer rounded-lg hover:bg-surface-hover" onClick={() => task.takeOver(page.id)}>
                    {"↗   " + page.label}
                  </div>
                ))}
                <div class="flex flex-row gap-2">
                  {pages.length > 0 && task.status !== "Yours" && (
                    <div class={button} onClick={() => task.takeOver()}>Take over</div>
                  )}
                  {running ? (
                    <div class={button} onClick={() => task.stop()}>Stop</div>
                  ) : (
                    <div class={button} onClick={() => {
                      tasks.current = tasks.current.filter(other => other !== task);
                      render();
                    }}>Dismiss</div>
                  )}
                </div>
              </div>
            )}
          </div>
        );
      })}
      {here && remaining.map(plan => (
        <div class="flex flex-row justify-between p-3 rounded-xl bg-surface-hover hover:bg-surface cursor-pointer shrink-0" onClick={() => {
          const current = active();
          if (!current || current.windowId !== here.windowId || current.profile !== here.profile) return;
          if (tasks.current.some(task => task.scope.windowId === here.windowId &&
            task.scope.profile === here.profile && task.plan === plan)) return;
          const task = new Task(plan, here, { open, list, activate }, render);
          tasks.current.push(task);
          render();
          task.step();
        }}>
          <div class="text-sm font-medium">{plan.title}</div>
          <div class="text-xs text-foreground font-medium">Start  +</div>
        </div>
      ))}
      <div class="text-xs text-muted">Each demo opens three background tabs. Stopping or dismissing keeps your tabs.</div>
    </div>
  );
}
