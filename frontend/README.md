# Ging Gang Frontend

A modern chat application with friend discovery based on personality matching.

## Structure

```
frontend/
├── index.html          # Home page (redirects based on auth state)
├── main.js            # Home page logic
├── config.js          # Server configuration
├── utils.js           # Shared utilities (hashing, etc.)
├── login/
│   └── index.html     # Login page
├── signup/
│   └── index.html     # Registration page
├── chat/
│   ├── index.html     # Main chat interface
│   ├── main.js        # Chat UI logic
│   └── sim.js         # API client and data management
├── test/
│   └── index.html     # Test page for debugging
└── data/              # Static assets (profile pictures)
```

## Features

- **User Authentication**: Login and registration with password hashing
- **Chat Interface**: Real-time messaging with friends
- **Friend Discovery**: Visual canvas for finding similar users
- **Profile Bot**: AI assistant to help build your profile
- **WebSocket Support**: Real-time message updates
- **Session Management**: Automatic session handling and expiration detection

## Setup

1. Update `config.js` with your backend server details:
   ```javascript
   const SERVER_CONFIG = {
       host: '127.0.0.1',  // Your backend host
       port: 3000,         // Your backend port
   };
   ```

2. Serve the frontend directory with a web server:
   ```bash
   # Using Python
   python3 -m http.server 8000
   
   # Using Node.js (http-server)
   npx http-server -p 8000
   
   # Using PHP
   php -S localhost:8000
   ```

3. Navigate to `http://localhost:8000` in your browser

## Usage

### New Users
1. Go to `/signup/` or click "Sign Up" from home
2. Enter username, email, and password (min 6 characters)
3. Click "Register"
4. You'll be redirected to login

### Existing Users
1. Go to `/login/` or click "Login" from home
2. Enter email and password
3. Click "Login"
4. You'll be redirected to the chat interface

### Chat Interface
- **Left Panel**: Your friends list and pending requests
- **Middle Panel**: Chat messages
- **Right Panel**: Contact details (can be toggled)
- **Bottom Button**: Toggle between chat view and friend discovery canvas

### Friend Discovery
- Click the "+" button to enter discovery mode
- Interactive canvas shows potential friends based on similarity
- Click on a circle to add them to pending requests
- Hover to see their profile information

## API Endpoints Used

The frontend expects these backend endpoints:

- `POST /signup` - Create new user account
- `POST /login` - Authenticate user
- `POST /logout` - End session
- `GET /me` - Get current user info
- `GET /friends` - Get friend list
- `GET /similar_friends` - Find similar users
- `GET /chat/history?target_user_id={id}` - Get chat history
- `POST /chat/send_text` - Send a message
- `POST /user/description` - Interact with profile bot
- `WS /msg_handle_ws` - WebSocket for real-time updates

## Configuration

### Server Config (`config.js`)
Update the host and port to match your backend:

```javascript
const SERVER_CONFIG = {
    host: '127.0.0.1',
    port: 3000,
};
```

### Debug Mode (`chat/sim.js`)
For development, you can enable debug mode:

```javascript
const DEBUGGING = true;   // Use simulated data instead of API
const DEBUGGING2 = true;  // Use simulated friend discovery
```

**Note**: Set both to `false` for production use.

## Browser Support

- Chrome/Edge (latest)
- Firefox (latest)
- Safari (latest)

Requires:
- ES6+ JavaScript support
- WebSocket API
- Fetch API
- LocalStorage

## Security Notes

1. **Password Hashing**: Passwords are hashed client-side using SHA-256 before sending to server
2. **HTTPS**: For production, serve over HTTPS
3. **Session Cookies**: Uses `credentials: 'include'` for automatic session handling
4. **CORS**: Backend must allow cross-origin requests from frontend domain

## Troubleshooting

### Can't connect to backend
- Check `config.js` has correct host and port
- Verify backend is running
- Check browser console for CORS errors
- Ensure backend CORS is configured correctly

### Session expires immediately
- Backend may not be setting cookies correctly
- Check browser's cookie settings
- Verify `credentials: 'include'` is in all fetch calls

### WebSocket connection fails
- Verify backend WebSocket endpoint is `/msg_handle_ws`
- Check if firewall is blocking WebSocket connections
- Look for `ws://` connection errors in browser console

### Messages not sending
- Ensure you've selected a contact first
- Check browser console for error messages
- Verify you're logged in (session valid)

## Development

### File Structure Best Practices
- Keep API logic in `chat/sim.js`
- Keep UI logic in `chat/main.js`
- Keep shared utilities in `utils.js`
- Keep server config in `config.js`

### Adding New Features
1. Update API client in `sim.js` if needed
2. Update UI in `main.js`
3. Update HTML if new elements needed
4. Test with both debug mode on and off

## License

See LICENSE file in repository root.
