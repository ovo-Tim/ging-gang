/**
 * Error handling UI component
 */

let error_overlay, error_title, error_message, error_retry, error_login, error_close, error_buttons;
let current_error_type = null; // 'simple', 'auth', 'connection'

export function initErrorHandler(elements) {
    error_overlay = elements.error_overlay;
    error_title = elements.error_title;
    error_message = elements.error_message;
    error_retry = elements.error_retry;
    error_login = elements.error_login;
    error_close = elements.error_close || document.querySelector('#error-close');
    error_buttons = document.querySelector('.error-buttons');
    
    // Error overlay event handlers
    error_retry.addEventListener('click', () => {
        if (current_error_type === 'connection') {
            hide_error();
            window.location.reload();
        }
    });

    error_login.addEventListener('click', () => {
        if (current_error_type === 'auth') {
            hide_error();
            window.location.href = '/login/';
        } else if (current_error_type === 'connection') {
            // Cancel button for connection errors
            hide_error();
        }
    });

    // Close button - use event delegation or direct listener
    const attachCloseListener = (btn) => {
        if (btn && !btn.hasAttribute('data-listener-attached')) {
            btn.addEventListener('click', (e) => {
                e.preventDefault();
                e.stopPropagation();
                hide_error();
            });
            btn.setAttribute('data-listener-attached', 'true');
        }
    };
    
    if (error_close) {
        attachCloseListener(error_close);
    } else {
        // Fallback: try to find it later
        setTimeout(() => {
            error_close = document.querySelector('#error-close');
            attachCloseListener(error_close);
        }, 100);
    }

    // Close on overlay click (outside the error content)
    error_overlay.addEventListener('click', (e) => {
        if (e.target === error_overlay) {
            hide_error();
        }
    });

    // Close on ESC key
    document.addEventListener('keydown', (e) => {
        if (e.key === 'Escape' && error_overlay.classList.contains('show')) {
            hide_error();
        }
    });
}

export function show_error(title, message) {
    error_title.textContent = title;
    error_message.textContent = message;
    current_error_type = 'simple';
    
    // Hide buttons container for simple warnings
    if (!error_buttons) {
        error_buttons = document.querySelector('.error-buttons');
    }
    if (error_buttons) {
        error_buttons.style.display = 'none';
    }
    
    // Hide all buttons individually to ensure they're not visible
    if (!error_retry) {
        error_retry = document.querySelector('#error-retry');
    }
    if (error_retry) {
        error_retry.style.display = 'none';
    }
    
    if (!error_login) {
        error_login = document.querySelector('#error-login');
    }
    if (error_login) {
        error_login.style.display = 'none';
    }
    
    // Show close button for simple warnings
    if (!error_close) {
        error_close = document.querySelector('#error-close');
    }
    if (error_close) {
        error_close.style.display = 'flex';
        // Ensure event listener is attached
        if (!error_close.hasAttribute('data-listener-attached')) {
            error_close.addEventListener('click', (e) => {
                e.preventDefault();
                e.stopPropagation();
                hide_error();
            });
            error_close.setAttribute('data-listener-attached', 'true');
        }
    }
    
    error_overlay.classList.add('show');
}

export function hide_error() {
    error_overlay.classList.remove('show');
    current_error_type = null;
}

export function handle_auth_error() {
    error_title.textContent = 'Authentication Required';
    error_message.textContent = 'Your session has expired or you are not logged in. Please log in again.';
    current_error_type = 'auth';
    
    // Show buttons container and only login button for auth errors
    if (error_buttons) {
        error_buttons.style.display = 'flex';
    }
    if (error_retry) error_retry.style.display = 'none';
    if (error_login) {
        error_login.style.display = 'inline-block';
        error_login.textContent = 'Go to Login';
    }
    
    // Hide close button for auth errors (user must login)
    if (!error_close) {
        error_close = document.querySelector('#error-close');
    }
    if (error_close) {
        error_close.style.display = 'none';
    }
    
    error_overlay.classList.add('show');
}

export function handle_connection_error() {
    error_title.textContent = 'Connection Error';
    error_message.textContent = 'Unable to connect to the server. Please check your connection and try again.';
    current_error_type = 'connection';
    
    // Show buttons container and both buttons for connection errors
    if (error_buttons) {
        error_buttons.style.display = 'flex';
    }
    if (error_retry) error_retry.style.display = 'inline-block';
    if (error_login) {
        error_login.style.display = 'inline-block';
        error_login.textContent = 'Cancel';
    }
    
    // Hide close button for connection errors (use Cancel instead)
    if (!error_close) {
        error_close = document.querySelector('#error-close');
    }
    if (error_close) {
        error_close.style.display = 'none';
    }
    
    error_overlay.classList.add('show');
}
