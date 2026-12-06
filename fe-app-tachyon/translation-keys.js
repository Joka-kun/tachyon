import ts from 'typescript';

const SIMPLE_TRANSLATION_CALLS = new Set(['_', 'translate']);
const BILINGUAL_TRANSLATION_CALLS = new Set(['tr', '_tr']);

export function extractTranslationKeys(source, fileName = 'generated.js') {
    const sourceFile = ts.createSourceFile(
        fileName,
        source,
        ts.ScriptTarget.Latest,
        false, // The visitor never reads parent pointers.
        ts.ScriptKind.JS,
    );
    const keys = new Set();

    const addLiteral = (node) => {
        if (node && ts.isStringLiteral(node)) {
            const key = node.text.trim();
            if (key) keys.add(key);
        }
    };

    function visit(node) {
        if (ts.isCallExpression(node) && ts.isIdentifier(node.expression)) {
            const name = node.expression.text;
            if (SIMPLE_TRANSLATION_CALLS.has(name)) {
                addLiteral(node.arguments[0]);
            } else if (BILINGUAL_TRANSLATION_CALLS.has(name)) {
                addLiteral(node.arguments[1]);
            }
        }
        ts.forEachChild(node, visit);
    }

    visit(sourceFile);
    return keys;
}
