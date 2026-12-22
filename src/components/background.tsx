import { useRef, useState } from "react";
import { DIALOG_ICON, PauseIcon, PlayIcon, SpinnerIcon, type Tone } from "cissia";

type Layer = { id: number; src: string; ready: boolean };

const CAN_PLAY_H264 = document.createElement("video").canPlayType('video/mp4; codecs="avc1.640028"') !== "";
const CONTROL = "rounded-full bg-black/50 border border-white/20 hover:bg-black/70 hover:border-white/40 flex items-center justify-center shadow-xl text-white/90 hover:text-white";

const isMp4 = (src: string) => src.startsWith("data:video/mp4") || src.split(/[?#]/)[0].toLowerCase().endsWith(".mp4");
const isVideo = (src: string) => src.startsWith("data:video/") || /\.(webm|mp4)$/i.test(src.split(/[?#]/)[0]);

export default function Background({ live, still, theme, pageOpen }: { live?: string; still?: string; theme: Tone; pageOpen: boolean }) {
    const [failed, setFailed] = useState<string[]>([]);
    const [pausedSrc, setPausedSrc] = useState("");
    const [layers, setLayers] = useState<Layer[]>([]);
    const nextId = useRef(0);
    const video = useRef<HTMLVideoElement>(null);

    // The video plays when QtWebEngine can decode, otherwise the static background
    const src = [live, still].find((src) => src && !failed.includes(src) && (CAN_PLAY_H264 || !isMp4(src))) ?? "";
    const top = layers[layers.length - 1];

    if ((top?.src ?? "") !== src) setLayers(src ? [...layers.filter((layer) => layer.ready).slice(-1), { id: nextId.current++, src, ready: false }] : []);

    const ready = (id: number) => {
        setLayers((current) => current.map((layer) => (layer.id === id ? { ...layer, ready: true } : layer)));
        setTimeout(() => setLayers((current) => (current.some((layer) => layer.id === id) ? current.slice(current.findIndex((layer) => layer.id === id)) : current)), 350);
    };
    const togglePause = () => {
        if (video.current?.paused) video.current.play().catch(() => {});
        else video.current?.pause();
        setPausedSrc(pausedSrc === src ? "" : src);
    };

    return (
        <>
            <div className="absolute inset-0 -z-10 pointer-events-none overflow-hidden">
                <div className={`absolute inset-0 transition-transform duration-300 ease-out ${pageOpen ? "scale-[1.03]" : ""}`}>
                    {top && !layers.some((layer) => layer.ready) && <div className="absolute inset-0 bg-[radial-gradient(circle_at_20%_20%,rgba(90,70,140,0.35),rgba(20,15,30,0.9)_60%),radial-gradient(circle_at_80%_80%,rgba(60,100,160,0.25),rgba(10,10,20,0.95)_55%)]" />}
                    {layers.map((layer) => {
                        const className = `absolute inset-0 w-full h-full object-cover transition-opacity duration-300 ease-out ${layer.ready ? "opacity-100" : "opacity-0"}`;
                        const onError = () => setFailed((current) => [...current, layer.src]);
                        return isVideo(layer.src) ? (
                            <video key={layer.id} ref={layer === top ? video : undefined} src={layer.src} autoPlay={pausedSrc !== layer.src} muted loop playsInline className={className} onCanPlay={() => ready(layer.id)} onError={onError} />
                        ) : (
                            <img key={layer.id} src={layer.src} alt="" decoding="async" className={className} onLoad={() => ready(layer.id)} onError={onError} />
                        );
                    })}
                </div>
                {top && !top.ready && (
                    <div className="absolute inset-0 flex items-center justify-center">
                        <SpinnerIcon className={`w-10 h-10 animate-spin ${DIALOG_ICON[theme]}`} />
                    </div>
                )}
            </div>

            {!pageOpen && isVideo(src) && (
                <button onClick={togglePause} title={pausedSrc === src ? "Play" : "Pause"} className={`absolute bottom-4 left-1/2 -translate-x-1/2 z-20 w-10 h-10 ${CONTROL} opacity-0 translate-y-2 group-hover/main:opacity-100 group-hover/main:translate-y-0 transition-all duration-300 ease-out`}>
                    {pausedSrc === src ? <PlayIcon className="w-4 h-4 ml-0.5" fill="currentColor" /> : <PauseIcon className="w-4 h-4" />}
                </button>
            )}
        </>
    );
}
