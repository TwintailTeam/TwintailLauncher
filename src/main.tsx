import React from "react";
import ReactDOM from "react-dom/client";
import { invoke, listen, ready } from "@xiao/api";
import App from "./App";
import "./App.css";

ready().then(() => {
    preconnectAssetHosts();
    listen("launcher://repository-sync", preconnectAssetHosts);
    ReactDOM.createRoot(document.getElementById("root")!).render(
        <React.StrictMode>
            <App />
        </React.StrictMode>,
    );
});

function preconnectAssetHosts() {
    invoke<Record<string, any>[]>("get_games").then((games) => {
        const urls: string[] = games.flatMap((game) => game.regions.flatMap((region: Record<string, any>) => [region.icon, region.hero, region.background, region.live_background])).filter(Boolean);
        const origins = new Set(urls.flatMap((url) => { try { return [new URL(url).origin]; } catch { return []; } }));
        for (const origin of origins) {
            if (document.head.querySelector(`link[rel="preconnect"][href="${origin}"]`)) continue;
            for (const rel of ["dns-prefetch", "preconnect"]) {
                const link = document.createElement("link");
                link.rel = rel;
                link.href = origin;
                document.head.appendChild(link);
            }
        }
    });
}
