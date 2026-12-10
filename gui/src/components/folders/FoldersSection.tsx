import * as commands from "../../backend/commands";
import type { FolderView } from "../../backend/types";
import { useMessages } from "../../i18n";
import { selectReady, useStore } from "../../store";
import { Section } from "../common/Section";
import { FolderIcon, PlusIcon } from "../icons";
import { FolderRow } from "./FolderRow";

/** The shared folders, one row each, or an empty state that invites adding the first. */
export function FoldersSection({ folders }: { folders: FolderView[] }) {
  const ready = useStore(selectReady);
  const run = useStore((state) => state.run);
  const m = useMessages();
  const addFolder = () => run(commands.addFolder);

  const addButton = folders.length > 0 && (
    <button
      className="text-button accent"
      disabled={!ready}
      onClick={addFolder}
    >
      <PlusIcon className="plus" />
      <span>{m.folders.addFolder}</span>
    </button>
  );

  return (
    <Section title={m.folders.sectionTitle} action={addButton}>
      {folders.length > 0 ? (
        <ul className="list">
          {folders.map((folder) => (
            <FolderRow key={folder.id} folder={folder} />
          ))}
        </ul>
      ) : (
        <div className="empty-state">
          <span className="chip large" aria-hidden="true">
            <FolderIcon />
          </span>
          <p className="empty-title">{m.folders.emptyTitle}</p>
          <p className="hint">{m.folders.emptyHint}</p>
          <button className="primary" disabled={!ready} onClick={addFolder}>
            {m.folders.addFolder}
          </button>
        </div>
      )}
    </Section>
  );
}
