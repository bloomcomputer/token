import { useEffect, useState } from "react";
import { idlSendMessage, type IDLEntry } from "../../idl";
import { Collapse, Spin, type CollapseProps } from "antd";

export function EntriesTab() {
  const [entries, setEntries] = useState<IDLEntry[]>([]);
  useEffect(() => {
    idlSendMessage("GET_ENTRIES", undefined).then((entries) => {
      setEntries(entries);
    });
  });

  const items: CollapseProps["items"] = entries.map((entry) => ({
    key: entry.url,
    label: entry.url,
    children: <p>{entry.html}</p>,
  }));

  if (items.length === 0) {
    return <Spin />;
  }

  return <Collapse items={items} />;
}
