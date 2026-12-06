import "./styles.css";
import "@/i18n";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { HomePage } from "@/pages/HomePage";

const root = document.getElementById("root");
if (root) {
	createRoot(root).render(
		<StrictMode>
			<HomePage />
		</StrictMode>,
	);
}
