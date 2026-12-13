export type Source = { label: string; url: string };
export type Plan = { title: string; sources: Source[] };
type Scope = { windowId: string; profile: string };
type Tab = Scope & { id: string };
type Host = {
  open(url: string, options: Scope & { background: true }): Promise<string | null>;
  activate(id: string): Promise<void>;
  list(): Tab[];
};

export class Task {
  status = "Running";
  collapsed = false;
  opened = 0;
  pages: { id: string; label: string }[] = [];
  timer?: number;
  readonly plan: Plan;
  readonly scope: Scope;
  readonly host: Host;
  readonly render: () => void;

  constructor(plan: Plan, scope: Scope, host: Host, render: () => void) {
    this.plan = plan;
    this.scope = { windowId: scope.windowId, profile: scope.profile };
    this.host = host;
    this.render = render;
  }

  async step() {
    if (this.status !== "Running") return;
    const source = this.plan.sources[this.opened];
    try {
      const id = await this.host.open(source.url, { ...this.scope, background: true });
      if (this.status !== "Running") return;
      if (!id) throw new Error("No tab");
      this.pages.push({ id, label: source.label });
      this.opened++;
      if (this.opened === this.plan.sources.length) this.status = "Ready";
      else this.timer = setTimeout(() => this.step(), 4000);
    } catch {
      if (this.status === "Running") this.status = "Open failed";
    }
    this.render();
  }

  available() {
    const tabs = this.host.list().filter(tab =>
      tab.windowId === this.scope.windowId && tab.profile === this.scope.profile
    );
    return this.pages.filter(page => tabs.some(tab => tab.id === page.id));
  }

  stop() {
    if (this.timer !== undefined) clearTimeout(this.timer);
    this.status = "Stopped";
    this.render();
  }

  async takeOver(id?: string) {
    const pages = this.available();
    const page = id ? pages.find(page => page.id === id) : pages[pages.length - 1];
    if (this.status === "Running") this.stop();
    this.status = "Tab unavailable";
    if (page) {
      this.status = "Yours";
      try {
        await this.host.activate(page.id);
      } catch {
        this.status = "Tab unavailable";
      }
    }
    this.render();
  }
}
