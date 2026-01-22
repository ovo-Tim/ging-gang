/**
 * Error handling UI component
 */

let error_overlay, error_title, error_message, error_retry, error_login;

export function initErrorHandler(elements) {
    error_overlay = elements.error_overlay;
    error_title = elements.error_title;
    error_message = elements.error_message;
    error_retry = elements.error_retry;
    error_login = elements.error_login;
    
    // Error overlay event handlers
    error_retry.addEventListener('click', () => {
        hide_error();
        window.location.reload();
    });

    error_login.addEventListener('click', () => {
        hide_error();
        window.location.href = '/login/';
    });
}

export function show_error(title, message) {
    error_title.textContent = title;
    error_message.textContent = message;
    error_overlay.classList.add('show');
}

export function hide_error() {
    error_overlay.classList.remove('show');
}

export function handle_auth_error() {
    show_error('Authentication Required', 'Your session has expired or you are not logged in. Please log in again.');
    error_retry.style.display = 'none';
    error_login.textContent = 'Go to Login';
}

export function handle_connection_error() {
    show_error('Connection Error', 'Unable to connect to the server. Please check your connection and try again.');
    error_retry.style.display = 'inline-block';
    error_login.textContent = 'Cancel';
}
