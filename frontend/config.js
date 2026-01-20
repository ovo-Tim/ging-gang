// Server configuration
const SERVER_CONFIG = {
    host: '172.16.3.234',
    port: 3000,
    get baseUrl() {
        return `http://${this.host}:${this.port}`;
    }
};

// Make available as global variable (works for both regular scripts and ES modules)
if (typeof window !== 'undefined') {
    window.SERVER_CONFIG = SERVER_CONFIG;
}

