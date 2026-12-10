import * as commands from "../../backend/commands";
import type { ServerView } from "../../backend/types";
import { useMessages } from "../../i18n";
import { selectReady, useStore } from "../../store";
import { Section } from "../common/Section";
import { SwitchRow } from "../common/SwitchRow";
import { DeviceRow } from "./DeviceRow";

/**
 * Who can connect: the pairing-code switch, then the paired devices. With pairing on and none
 * paired yet, a hint says where codes will appear.
 */
export function DevicesSection({ server }: { server: ServerView }) {
  const ready = useStore(selectReady);
  const run = useStore((state) => state.run);
  const m = useMessages();
  const { devices } = server;

  return (
    <Section title={m.devices.sectionTitle}>
      <SwitchRow
        title={m.devices.requirePairingTitle}
        hint={m.devices.requirePairingHint}
        checked={server.pairing}
        disabled={!ready}
        onChange={(on) => run(commands.setPairing, on)}
      />
      {devices.length > 0 && (
        <ul className="list" aria-label={m.devices.pairedListLabel}>
          {devices.map((device) => (
            <DeviceRow key={device.clientId} device={device} />
          ))}
        </ul>
      )}
      {server.pairing && devices.length === 0 && (
        <p className="empty">{m.devices.emptyHint}</p>
      )}
    </Section>
  );
}
