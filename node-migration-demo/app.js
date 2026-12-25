const express = require('express');
import { greeting } from './utils.js';

const app = express();

app.get("/", (req, res) => {
    res.send("Welcome! This Node.js Express app now runs natively on Daku!");
});

app.get("/api/status", (req, res) => {
    res.json({ status: "ok", migrated: true, runtime: "Daku" });
});

app.listen(3020);
