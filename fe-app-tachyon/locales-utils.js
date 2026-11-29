export function getGitUser(defaultName = 'Tachyon', defaultEmail = 'dushnilin@gmail.com') {
    return {
        name: defaultName,
        email: defaultEmail,
    };
}

export function parseLocaleCalls(raw) {
    const calls = JSON.parse(raw);
    if (!Array.isArray(calls) || calls.length === 0) {
        throw new Error('Empty or invalid translation extraction');
    }
    const keys = new Set();
    for (const entry of calls) {
        if (!entry || typeof entry.key !== 'string' || !entry.key.trim()
            || keys.has(entry.key) || !Array.isArray(entry.places)
            || entry.places.length === 0
            || entry.places.some(place => typeof place !== 'string' || !place.trim())
            || (entry.ru !== undefined && typeof entry.ru !== 'string')) {
            throw new Error('Invalid or duplicate translation extraction entry');
        }
        keys.add(entry.key);
    }
    return calls;
}
