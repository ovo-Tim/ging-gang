/**
 * Server Configuration
 * 
 * Update the host and port to match your backend server.
 * The baseUrl is automatically constructed from host and port.
 */
const SERVER_CONFIG = {
    // Localhost for development
    host: window.location.hostname,
    
    // Uncomment to use a different host (e.g., for network testing)
    // host: '172.16.3.193',
    
    // Backend server port
    port: 3000,
    
    // Auto-generated base URL
    get baseUrl() {
        return `http://${this.host}:${this.port}`;
    }
};

// Make available as global variable (works for both regular scripts and ES modules)
if (typeof window !== 'undefined') {
    window.SERVER_CONFIG = SERVER_CONFIG;
}

