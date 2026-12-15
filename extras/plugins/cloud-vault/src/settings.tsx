import type { ViewContext } from "ardia/ui";
import { TextInput } from "ardia/widgets";
import { companionReady, controller, startRuntime } from "./runtime.ts";
import { masked, maskedEdit, syncLabel } from "./mask.ts";
import { PanelState, submitSignIn } from "./editor.ts";
import { VERIFY_EMAIL } from "./controller.ts";
import type { Device } from "./api.ts";

const IDLE_CHOICES = [5, 15, 30, 60];

function Button(props: { label: string; onClick: () => void; primary?: boolean; danger?: boolean; active?: boolean }) {
  const tone = props.primary || props.active
    ? "bg-accent text-background"
    : props.danger
      ? "bg-surface-hover text-danger"
      : "bg-surface-hover text-foreground";
  return (
    <div class={`px-3 py-1 rounded-full text-xs cursor-pointer shrink-0 ${tone}`} onClick={() => props.onClick()}>
      {props.label}
    </div>
  );
}

function Field(props: { placeholder: string; value: string; onChange: (value: string) => void; onSubmit?: (value: string) => void }) {
  return (
    <div class="rounded-lg bg-surface-hover px-2 py-1">
      <TextInput placeholder={props.placeholder} value={props.value} onChange={props.onChange} onSubmit={props.onSubmit ?? (() => {})} />
    </div>
  );
}

function SecretField(props: { placeholder: string; secret: string; onChange: (value: string) => void; onSubmit: () => void }) {
  return (
    <Field
      placeholder={props.placeholder}
      value={masked(props.secret)}
      onChange={(shown: string) => props.onChange(maskedEdit(props.secret, shown))}
      onSubmit={() => props.onSubmit()}
    />
  );
}

function Status() {
  const view = controller.view();
  return (
    <div class="flex flex-col gap-1 shrink-0">
      {view.busy ? <div class="text-xs text-muted">{`${view.busy}…`}</div> : null}
      {view.error ? <div class="text-xs text-danger">{view.error}</div> : null}
      {view.notice ? <div class="text-xs text-muted">{view.notice}</div> : null}
      {view.damaged > 0 ? <div class="text-xs text-danger">{`${view.damaged} item${view.damaged === 1 ? "" : "s"} failed their integrity check and are hidden`}</div> : null}
      {companionReady() ? null : <div class="text-xs text-muted">Waiting for the Cloud Vault companion extension…</div>}
    </div>
  );
}

function IdlePicker() {
  const view = controller.view();
  return (
    <div class="flex flex-col gap-1">
      <div class="text-xs font-semibold">Auto-lock after inactivity</div>
      <div class="flex flex-row flex-wrap gap-2">
        {IDLE_CHOICES.map((minutes) => (
          <Button
            key={String(minutes)}
            label={`${minutes} min`}
            active={view.idleMinutes === minutes}
            onClick={() => controller.configure(view.server, minutes).catch(() => {})}
          />
        ))}
      </div>
    </div>
  );
}

function SignInCard(props: { state: PanelState }) {
  const { state } = props;
  const submit = (create: boolean) => {
    submitSignIn(controller, { server: state.server, email: state.email }, state.takeSecret(), create).catch(() => {});
  };
  const unverified = controller.view().error === VERIFY_EMAIL;
  return (
    <div class="flex flex-col gap-2">
      <div class="text-sm font-semibold">Sign in to Cloud Vault</div>
      <div class="text-xs text-muted">Your master password never leaves this Mac. The server only stores ciphertext. Once signed in, click the Cloud Vault extension icon to open the side panel.</div>
      <Field placeholder="Server" value={state.server} onChange={(value) => state.setServer(value)} />
      <Field placeholder="Email" value={state.email} onChange={(value) => state.setEmail(value)} />
      <SecretField placeholder="Master password" secret={state.secret} onChange={(value) => state.setSecret(value)} onSubmit={() => submit(false)} />
      <div class="flex flex-row flex-wrap gap-2">
        <Button label="Sign In" primary onClick={() => submit(false)} />
        <Button label="Create Vault" onClick={() => submit(true)} />
        {unverified ? <Button label="Resend Verification Email" onClick={() => controller.resendVerification(state.email).catch(() => {})} /> : null}
      </div>
    </div>
  );
}

function AccountCard(props: { state: PanelState; devices: Device[] | null; onLoadDevices: () => void; onRevokeDevice: (id: string) => void }) {
  const { state, devices } = props;
  const view = controller.view();
  const locked = view.phase === "locked";
  const unlock = () => {
    controller.unlock(state.takeSecret()).catch(() => {});
  };
  const reauth = () => {
    controller.reauthenticate(state.takeSecret()).catch(() => {});
  };
  return (
    <div class="flex flex-col gap-3">
      <div class="flex flex-col gap-1">
        <div class="text-sm font-semibold">{view.email || "Signed in"}</div>
        <div class="text-xs text-muted">{`${view.server} · ${locked ? "Locked" : syncLabel(view.lastSyncAt, view.pending, Date.now())}`}</div>
      </div>
      {view.sessionExpired ? (
        <div class="flex flex-col gap-2">
          <div class="text-xs text-danger">Session expired — sign in again to resume sync.</div>
          <SecretField placeholder="Master password" secret={state.secret} onChange={(value) => state.setSecret(value)} onSubmit={reauth} />
          <div class="flex flex-row gap-2">
            <Button label="Sign In Again" primary onClick={reauth} />
          </div>
        </div>
      ) : locked ? (
        <div class="flex flex-col gap-2">
          <SecretField placeholder="Master password" secret={state.secret} onChange={(value) => state.setSecret(value)} onSubmit={unlock} />
          <div class="flex flex-row flex-wrap gap-2">
            <Button label="Unlock" primary onClick={unlock} />
            <Button label="Sign Out" danger onClick={() => controller.signOut().catch(() => {})} />
          </div>
        </div>
      ) : (
        <div class="flex flex-row flex-wrap gap-2">
          <Button label="Sync Now" onClick={() => controller.sync().catch(() => {})} />
          <Button label="Lock" onClick={() => controller.lock()} />
          <Button label="Devices" onClick={() => props.onLoadDevices()} />
          <Button label="Sign Out" danger onClick={() => controller.signOut().catch(() => {})} />
        </div>
      )}
      {devices && !locked ? (
        <div class="flex flex-col gap-2 pt-2 border-t border-border">
          <div class="text-xs font-semibold">Signed-in devices</div>
          {devices.length === 0 ? (
            <div class="text-xs text-muted">No active sessions found.</div>
          ) : (
            devices.map((device) => (
              <div key={device.id} class="flex flex-row items-center justify-between gap-2">
                <div class="flex flex-col min-w-0">
                  <div class="text-xs truncate">{device.userAgent || "Ardia browser"}</div>
                  <div class="text-xs text-muted truncate">{device.current ? "This device" : device.ipAddress || "Active session"}</div>
                </div>
                {device.current ? null : <Button label="Revoke" danger onClick={() => props.onRevokeDevice(device.id)} />}
              </div>
            ))
          )}
        </div>
      ) : null}
    </div>
  );
}

export default function CloudVaultSettings(_props: {}, cx: ViewContext<{}>) {
  const [, setVersion] = cx.useState<number>(0);
  const [devices, setDevices] = cx.useState<Device[] | null>(null);
  const panel = cx.useRef<PanelState | null>(null);
  if (!panel.current) {
    const rerender = () => setVersion((version) => version + 1);
    const state = new PanelState(controller, rerender);
    panel.current = state;
    startRuntime();
    controller.subscribe(() => {
      state.observe();
      if (controller.phase !== "unlocked") setDevices(null);
      rerender();
    });
  }
  const state = panel.current;
  const loadDevices = () => {
    controller
      .devices()
      .then((list) => {
        if (list) setDevices(list);
      })
      .catch(() => {});
  };
  const revokeDevice = (id: string) => {
    controller
      .revokeDevice(id)
      .then(() => loadDevices())
      .catch(() => {});
  };
  return (
    <div class="flex flex-col gap-3 p-4 w-full text-foreground" onClick={() => controller.touch()}>
      <div class="flex flex-col gap-1">
        <div class="text-sm font-semibold">Cloud Vault</div>
        <div class="text-xs text-muted">Account, sync server, and auto-lock settings.</div>
      </div>
      {controller.phase === "signedOut" ? (
        <SignInCard state={state} />
      ) : (
        <AccountCard state={state} devices={devices} onLoadDevices={loadDevices} onRevokeDevice={revokeDevice} />
      )}
      <IdlePicker />
      <Status />
    </div>
  );
}
