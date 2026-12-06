import i18n from "i18next";
import { initReactI18next } from "react-i18next";
import { fr } from "@/i18n/fr";
import { logger } from "@/lib/logger";

export const resources = {
	fr: { translation: fr },
} as const;

void i18n.use(initReactI18next).init({
	resources,
	lng: "fr",
	fallbackLng: "fr",
	interpolation: { escapeValue: false },
	returnNull: false,
});

function syncDocument(language: string): void {
	document.documentElement.lang = language;
	document.title = i18n.t("app.name");
	logger.debug("i18n.language", { language });
}
syncDocument(i18n.language);
i18n.on("languageChanged", syncDocument);

export default i18n;
