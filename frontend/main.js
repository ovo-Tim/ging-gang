// Main entry point - checks authentication and redirects accordingly

async function checkAuth() {
    try {
        const response = await fetch(`${SERVER_CONFIG.baseUrl}/me`, {
            method: 'GET',
            credentials: 'include',
            cache: 'no-store'
        });

        if (response.ok) {
            const data = await response.json();
            if (data && data.user) {
                // User is logged in, redirect to chat
                window.location.href = '/chat/';
                return;
            }
        }
    } catch (error) {
        console.log('Not authenticated or server unavailable:', error);
    }

    // Not logged in, show login/signup options
    showAuthOptions();
}

function showAuthOptions() {
    const content = document.getElementById('content');
    if (!content) return;

    content.innerHTML = `
        <a href="/login/" class="btn btn-primary"><span>Login</span></a>
        <a href="/signup/" class="btn btn-secondary"><span>Sign Up</span></a>
    `;
}

// Check auth on page load
checkAuth();
