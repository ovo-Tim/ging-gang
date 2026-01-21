// Server configuration
const SERVER_CONFIG = {
    // host: '127.0.0.1',
    host: '172.16.3.193',
    port: 3000,
    get baseUrl() {
        return `http://${this.host}:${this.port}`;
    }
};

// Make available as global variable (works for both regular scripts and ES modules)
if (typeof window !== 'undefined') {
    window.SERVER_CONFIG = SERVER_CONFIG;
}

