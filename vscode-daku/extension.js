const vscode = require('vscode');
const path = require('path');

function activate(context) {
    let terminal = null;

    function getTerminal(cwd) {
        if (!terminal || terminal.exitStatus !== undefined) {
            terminal = vscode.window.createTerminal({ name: 'Daku', cwd });
        }
        terminal.show(true);
        return terminal;
    }

    const runCmd = vscode.commands.registerCommand('daku.runFile', async () => {
        const editor = vscode.window.activeTextEditor;
        if (!editor) return;
        await editor.document.save();
        const filePath = editor.document.fileName;
        const term = getTerminal(path.dirname(filePath));
        term.sendText(`daku run "${filePath}"`);
    });

    const buildCmd = vscode.commands.registerCommand('daku.buildFile', async () => {
        const editor = vscode.window.activeTextEditor;
        if (!editor) return;
        await editor.document.save();
        const filePath = editor.document.fileName;
        const term = getTerminal(path.dirname(filePath));
        term.sendText(`daku build "${filePath}"`);
    });

    context.subscriptions.push(runCmd, buildCmd);
}

function deactivate() {}

module.exports = { activate, deactivate };
