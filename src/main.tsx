import "../index.css";
import React from "react";
import ReactDOM from "react-dom/client";
import { ready } from "@xiao/api";
import App from "./App";
import "./App.css";

ready().then(() => {
    ReactDOM.createRoot(document.getElementById("root")!).render(
        <React.StrictMode>
            <App />
        </React.StrictMode>,
    );
});
