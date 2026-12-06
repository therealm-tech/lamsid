import { useTranslation } from "react-i18next";

export function HomePage() {
	const { t } = useTranslation();
	return (
		<>
			<header className="app-bar">
				<img className="app-bar__logo" src="/logo.svg" alt="" />
				<h1 className="app-bar__title">{t("app.name")}</h1>
			</header>
			<main className="page" />
		</>
	);
}
