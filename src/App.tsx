import { useState } from "react";
import { invoke } from "@xiao/api";
import { Button, Card, Input } from "cissia";

function App() {
    const [name, setName] = useState("");
    const [greeting, setGreeting] = useState("");

    async function greet() {
        setGreeting(await invoke<string>("greet", { name }));
    }

    return (
        <main className="flex min-h-screen flex-col items-center justify-center gap-6 p-8 text-center">
            <div>
                <h1 className="text-3xl font-bold">Welcome to xiao</h1>
                <p className="text-zinc-400">Qt WebEngine, Rust and React.</p>
            </div>

            <div className="flex w-full max-w-md flex-col gap-3 text-left">
                <Input label="Name" description="Who should Rust greet?" value={name} onChange={(e) => setName(e.target.value)} placeholder="Enter a name..." />
                <Button onClick={greet}>Greet</Button>
            </div>

            {greeting && (
                <Card className="w-full max-w-md">
                    <p>{greeting}</p>
                </Card>
            )}
        </main>
    );
}

export default App;
