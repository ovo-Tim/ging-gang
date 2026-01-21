# Quick Start Guide - Ging Gang

## For Users

### First Time Setup
1. Open the application in your browser
2. Click "Sign Up"
3. Enter your details:
   - Username (2-50 characters)
   - Email address
   - Password (minimum 6 characters)
4. Click "Register"
5. You'll be redirected to login
6. Enter your email and password
7. Click "Login"

### Using the Chat
1. **View Friends**: See your friends list in the left panel
2. **Start Chatting**: Click on a friend to view conversation
3. **Send Messages**: Type in the text box and press Enter or click ">"
4. **Find New Friends**: Click the "+" button to discover similar users
5. **Logout**: Click the "Logout" button in the left panel

### Profile Bot
- A special "Profile Buddy" contact appears in your friends list
- Chat with it to build your personality profile
- This helps the system find better matches for you

## For Developers

### Running Locally

**Backend** (from `/backend` directory):
```bash
cargo run
```

**Frontend** (from `/frontend` directory):
```bash
# Python 3
python3 -m http.server 8000

# OR Node.js
npx http-server -p 8000

# OR PHP
php -S localhost:8000
```

Then open `http://localhost:8000`

### Configuration

Edit `frontend/config.js`:
```javascript
const SERVER_CONFIG = {
    host: '127.0.0.1',  // Backend host
    port: 3000,         // Backend port
};
```

### Debug Mode

Edit `frontend/chat/sim.js`:
```javascript
const DEBUGGING = false;   // true = use fake data
const DEBUGGING2 = false;  // true = fake friend discovery
```

### Project Structure

```
ging-gang/
├── backend/           # Rust backend
│   ├── src/
│   │   ├── main.rs
│   │   ├── apis.rs    # API endpoints
│   │   └── ...
│   └── Cargo.toml
└── frontend/          # HTML/JS frontend
    ├── index.html     # Home page
    ├── login/         # Login page
    ├── signup/        # Registration
    ├── chat/          # Main app
    └── config.js      # Configuration
```

### Common Issues

**Can't login after signup?**
- Check backend is running
- Check browser console for errors
- Verify password meets minimum length (6 chars)

**Chat not loading?**
- Check `/me` endpoint returns your user
- Check WebSocket connection in Network tab
- Verify cookies are enabled

**Friend discovery not working?**
- Make sure debug mode is OFF
- Check backend `/similar_friends` endpoint
- Profile may not be complete yet

**Messages not sending?**
- Select a contact first
- Check you're logged in
- Verify contact is a friend, not pending

### Testing Endpoints

Use `frontend/test/index.html` to test the `/me` endpoint:
1. Open `http://localhost:8000/test/`
2. Click "Request /me"
3. Check the response

### Key Files to Know

- `frontend/chat/sim.js` - API client, all backend communication
- `frontend/chat/main.js` - UI logic for chat interface
- `frontend/utils.js` - Shared utilities (password hashing)
- `backend/src/apis.rs` - Backend API endpoints

## API Quick Reference

| Endpoint | Method | Purpose |
|----------|--------|---------|
| `/signup` | POST | Create account |
| `/login` | POST | Authenticate |
| `/logout` | POST | End session |
| `/me` | GET | Get current user |
| `/friends` | GET | Get friend list |
| `/similar_friends` | GET | Find matches |
| `/chat/history` | GET | Get messages |
| `/chat/send_text` | POST | Send message |
| `/user/description` | POST | Profile bot |
| `/msg_handle_ws` | WebSocket | Real-time updates |

## Keyboard Shortcuts

- **Enter** in message box: Send message
- **Ctrl+R**: Refresh page (reload messages)

## Tips

1. **Complete your profile** by chatting with Profile Buddy
2. **Use the discovery canvas** to find people with similar interests
3. **Keep your browser updated** for best compatibility
4. **Enable cookies** for session management
5. **Use Chrome/Firefox** for best experience

## Need Help?

1. Check browser console (F12) for errors
2. Check backend logs
3. Review `FRONTEND_FIXES.md` for known issues
4. Check `frontend/README.md` for detailed docs

## Security Notes

- Passwords are hashed before sending to server
- Sessions use HTTP-only cookies
- Use HTTPS in production
- Never commit `config.local.js` if you create one
