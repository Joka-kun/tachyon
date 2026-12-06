import fs from 'node:fs/promises';

export function getGitUser(defaultName = 'Tachyon', defaultEmail = 'dushnilin@gmail.com') {
    return {
        name: defaultName,
        email: defaultEmail,
    };
}

/** Ignore only the two volatile dates in the gettext header, not message content. */
export function withoutLocaleDates(content) {
    const boundary = content.indexOf('\n\n');
    if (boundary === -1) return content;
    const header = content.slice(0, boundary).replace(
        /^"(POT-Creation-Date|PO-Revision-Date): [^"\r\n]*\\n"$/gm,
        '"$1: <generated>\\n"'
    );
    return header + content.slice(boundary);
}

/** Preserve existing bytes and mtime when generation only changes header dates. */
export async function writeLocaleIfChanged(path, next) {
    let previous;
    try {
        previous = await fs.readFile(path, 'utf8');
    } catch (error) {
        if (error.code !== 'ENOENT') throw error;
    }
    if (previous !== undefined && withoutLocaleDates(previous) === withoutLocaleDates(next)) {
        return false;
    }
    await fs.writeFile(path, next, 'utf8');
    return true;
}

/** Mirror canonical locale bytes, preserving the destination mtime on an exact match. */
export async function copyLocaleIfChanged(source, destination) {
    const next = await fs.readFile(source);
    let previous;
    try {
        previous = await fs.readFile(destination);
    } catch (error) {
        if (error.code !== 'ENOENT') throw error;
    }
    if (previous !== undefined && previous.equals(next)) return false;
    await fs.writeFile(destination, next);
    return true;
}
