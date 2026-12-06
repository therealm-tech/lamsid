import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { fr } from "@/i18n/fr";
import { HomePage } from "@/pages/HomePage";

describe("home page", () => {
	it("names the app from the French catalog", () => {
		render(<HomePage />);
		expect(
			screen.getByRole("heading", { level: 1, name: fr.app.name }),
		).toBeInTheDocument();
	});

	it("leaves the page content empty", () => {
		render(<HomePage />);
		expect(screen.getByRole("main")).toBeEmptyDOMElement();
	});
});

describe("document", () => {
	it("is in French, titled after the app", () => {
		expect(document.documentElement.lang).toBe("fr");
		expect(document.title).toBe(fr.app.name);
	});
});
