import { createRoot } from "react-dom/client";
import { Tabs, type TabsProps } from "antd";
import { EntriesTab } from "./ui/components/EntriesTab";

function MainApp() {
  const items: TabsProps["items"] = [
    {
      key: "Entries",
      label: "Entries",
      children: <EntriesTab />,
    },
  ];

  return <Tabs defaultActiveKey="Entries" items={items} />;
}

const container = document.getElementById("root")!;
container.style.maxWidth = "768px";
container.style.margin = "0 auto";

const root = createRoot(container);
root.render(<MainApp />);
