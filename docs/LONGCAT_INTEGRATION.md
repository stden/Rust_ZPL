# LongCat AI Integration for Claude Code VS Code Extension

This document provides step-by-step instructions for configuring the Claude Code VS Code extension to use LongCat AI models as an alternative AI provider.

## About LongCat

**LongCat** is an AI service that provides OpenAI-compatible and Anthropic-compatible APIs with the following features:

- **Daily Free Quota**: 500,000 tokens per account, refreshed at midnight (Beijing Time)
- **Compatible APIs**: Both OpenAI and Anthropic API formats supported
- **No Credit Card Required**: Get started immediately with free daily quota

### Available Models

| Model Name | API Format | Description | Best For |
|-----------|-----------|-------------|----------|
| `LongCat-Flash-Chat` | OpenAI/Anthropic | High-performance general-purpose chat model | Fast responses, general coding tasks, chat |
| `LongCat-Flash-Thinking` | OpenAI/Anthropic | Deep-thinking model with enhanced reasoning | Complex analysis, architecture design, debugging |

## API Endpoints

- **OpenAI Format**: `https://api.longcat.chat/openai`
- **Anthropic Format**: `https://api.longcat.chat/anthropic` ✅ **(Use this for Claude Code)**

## Configuring Claude Code Extension

### Step 1: Install Claude Code Extension

If you haven't already:

1. Open VS Code
2. Go to Extensions (`Ctrl+Shift+X` or `Cmd+Shift+X`)
3. Search for "Claude Code"
4. Install the extension by **Anthropic**

### Step 2: Configure LongCat API

#### Option A: VS Code Settings UI (Recommended)

1. **Open Settings**
   - Press `Ctrl+,` (Windows/Linux) or `Cmd+,` (macOS)
   - Or: File → Preferences → Settings

2. **Search for "claude"** in the settings search bar

3. **Configure the following settings:**

   **Claude Code: API Key**
   ```
   YOUR_LONGCAT_API_KEY
   ```

   **Claude Code: API Base URL** (or similar setting)
   ```
   https://api.longcat.chat/anthropic
   ```

   **Claude Code: Model** (if available)
   ```
   LongCat-Flash-Chat
   ```
   or
   ```
   LongCat-Flash-Thinking
   ```

4. **Save and Reload**
   - Settings save automatically
   - Reload window: `Ctrl+Shift+P` → Type "Developer: Reload Window"

#### Option B: settings.json Configuration

Edit your VS Code `settings.json` file directly:

1. **Open Command Palette**: `Ctrl+Shift+P` (or `Cmd+Shift+P`)
2. **Type**: "Preferences: Open User Settings (JSON)"
3. **Add the following configuration:**

```json
{
  "claude-code.apiKey": "YOUR_LONGCAT_API_KEY",
  "claude-code.apiBaseUrl": "https://api.longcat.chat/anthropic",
  "claude-code.model": "LongCat-Flash-Chat",
  "claude-code.maxTokens": 4096,
  "claude-code.temperature": 0.7
}
```

**For thinking model:**
```json
{
  "claude-code.apiKey": "YOUR_LONGCAT_API_KEY",
  "claude-code.apiBaseUrl": "https://api.longcat.chat/anthropic",
  "claude-code.model": "LongCat-Flash-Thinking",
  "claude-code.maxTokens": 8192,
  "claude-code.temperature": 0.5
}
```

> **Note**: The exact setting names may vary depending on your Claude Code extension version. Check the extension settings for the correct names.

#### Option C: Environment Variables

Set environment variables before launching VS Code:

**Linux/macOS:**
```bash
export ANTHROPIC_API_KEY="YOUR_LONGCAT_API_KEY"
export ANTHROPIC_BASE_URL="https://api.longcat.chat/anthropic"
code .
```

**Windows (PowerShell):**
```powershell
$env:ANTHROPIC_API_KEY="YOUR_LONGCAT_API_KEY"
$env:ANTHROPIC_BASE_URL="https://api.longcat.chat/anthropic"
code .
```

**Windows (Command Prompt):**
```cmd
set ANTHROPIC_API_KEY=YOUR_LONGCAT_API_KEY
set ANTHROPIC_BASE_URL=https://api.longcat.chat/anthropic
code .
```

### Step 3: Verify Configuration

1. **Open Claude Code Chat**: Click the Claude Code icon in the sidebar or use `Ctrl+Shift+P` → "Claude Code: New Chat"
2. **Send a test message**: Type "Hello, please introduce yourself"
3. **Check the response**: You should receive a response from LongCat

## Model Selection Guide

### LongCat-Flash-Chat
**Use for:**
- ✅ Quick code suggestions
- ✅ General programming questions
- ✅ Code refactoring
- ✅ Writing documentation
- ✅ Unit test generation
- ✅ Fast iterations

**Settings:**
```json
{
  "claude-code.model": "LongCat-Flash-Chat",
  "claude-code.maxTokens": 4096,
  "claude-code.temperature": 0.7
}
```

### LongCat-Flash-Thinking
**Use for:**
- 🧠 Complex architecture design
- 🧠 Algorithm optimization
- 🧠 Debugging complex issues
- 🧠 Code review and analysis
- 🧠 System design discussions
- 🧠 Performance optimization

**Settings:**
```json
{
  "claude-code.model": "LongCat-Flash-Thinking",
  "claude-code.maxTokens": 8192,
  "claude-code.temperature": 0.5
}
```

## Quick Integration Examples (for API usage)

### OpenAI API Format

#### Python with OpenAI SDK

```python
from openai import OpenAI

client = OpenAI(
    api_key="YOUR_LONGCAT_API_KEY",
    base_url="https://api.longcat.chat/openai"
)

response = client.chat.completions.create(
    model="LongCat-Flash-Chat",
    messages=[
        {"role": "user", "content": "Explain async/await in Rust"}
    ],
    max_tokens=2000
)

print(response.choices[0].message.content)
```

#### cURL (OpenAI Format)

```bash
curl -X POST https://api.longcat.chat/openai/v1/chat/completions \
  -H "Authorization: Bearer YOUR_LONGCAT_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "model": "LongCat-Flash-Chat",
    "messages": [{"role": "user", "content": "Hello!"}],
    "max_tokens": 1000
  }'
```

### Anthropic API Format

#### Python with Anthropic SDK

```python
from anthropic import Anthropic

client = Anthropic(
    api_key="YOUR_LONGCAT_API_KEY",
    base_url="https://api.longcat.chat/anthropic/",
    default_headers={
        "Content-Type": "application/json",
        "Authorization": "Bearer YOUR_LONGCAT_API_KEY",
    }
)

response = client.messages.create(
    model="LongCat-Flash-Chat",
    max_tokens=1000,
    messages=[
        {"role": "user", "content": "Explain Result<T, E> in Rust"}
    ]
)

print(response.content[0].text)
```

#### cURL (Anthropic Format)

```bash
curl -X POST https://api.longcat.chat/anthropic/v1/messages \
  -H "Authorization: Bearer YOUR_LONGCAT_API_KEY" \
  -H "Content-Type: application/json" \
  -H "anthropic-version: 2023-06-01" \
  -d '{
    "model": "LongCat-Flash-Chat",
    "max_tokens": 1000,
    "messages": [{"role": "user", "content": "Hello!"}]
  }'
```

## Daily Quota Management

### Understanding Your Free Quota

- **Free tokens per day**: 500,000
- **Reset time**: Midnight (Beijing Time / UTC+8)
- **Rollover**: ❌ Unused tokens do NOT carry over to the next day
- **Monitoring**: Check usage in your LongCat dashboard

### Tips for Efficient Token Usage

1. **Use Flash-Chat for simple tasks** (uses fewer tokens)
2. **Use Flash-Thinking only when needed** (better reasoning, more tokens)
3. **Set appropriate max_tokens** (don't request more than you need)
4. **Cache frequently used code** (avoid re-analyzing the same code)

## Troubleshooting

### "API Key Invalid" or "Authentication Failed"

**Solution:**
1. Verify your API key is correct (no extra spaces)
2. Ensure the key format includes "Bearer" if required by the extension
3. Check that your LongCat account is active
4. Try regenerating your API key in the LongCat dashboard

### "Model Not Found" Error

**Solution:**
1. Verify model name spelling:
   - ✅ `LongCat-Flash-Chat` (correct)
   - ❌ `longcat-flash-chat` (wrong - case sensitive)
2. Check that the model is available in your LongCat plan
3. Try removing and re-entering the model name

### "Connection Timeout" or Network Errors

**Solution:**
1. Check your internet connection
2. Verify the base URL: `https://api.longcat.chat/anthropic`
3. Check if your firewall/proxy is blocking the connection
4. Try temporarily disabling VPN if you're using one

### Extension Not Using LongCat

**Solution:**
1. Reload VS Code window: `Ctrl+Shift+P` → "Developer: Reload Window"
2. Check that settings are in the correct scope (User vs Workspace)
3. Verify no conflicting settings in `.vscode/settings.json`
4. Check the Claude Code extension logs:
   - `Ctrl+Shift+P` → "Developer: Show Logs" → Select "Extension Host"

### Quota Exceeded Error

**Solution:**
1. Wait until midnight Beijing Time for quota reset
2. Check your current usage in LongCat dashboard
3. Consider upgrading to a paid plan if you need more tokens
4. Optimize your prompts to use fewer tokens

## Security Best Practices

### ✅ DO:
- Store API keys in VS Code settings (encrypted by VS Code)
- Use environment variables for sensitive environments
- Rotate API keys regularly (monthly recommended)
- Use different API keys for different projects
- Monitor unusual usage patterns

### ❌ DON'T:
- Commit API keys to version control (Git)
- Share API keys in chat or email
- Use the same API key across all team members
- Store API keys in plaintext files
- Expose API keys in screenshots or recordings

### Recommended: Using .env Files (for projects)

For project-specific configuration:

1. Create `.env` file in your project root:
```bash
LONGCAT_API_KEY=your_api_key_here
ANTHROPIC_BASE_URL=https://api.longcat.chat/anthropic
```

2. Add `.env` to `.gitignore`:
```bash
echo ".env" >> .gitignore
```

3. Load in VS Code tasks or launch configurations

## Advanced Configuration

### Custom Model Parameters

Fine-tune model behavior in `settings.json`:

```json
{
  "claude-code.apiKey": "YOUR_LONGCAT_API_KEY",
  "claude-code.apiBaseUrl": "https://api.longcat.chat/anthropic",
  "claude-code.model": "LongCat-Flash-Chat",
  "claude-code.maxTokens": 4096,
  "claude-code.temperature": 0.7,
  "claude-code.topP": 0.9,
  "claude-code.presencePenalty": 0.0,
  "claude-code.frequencyPenalty": 0.0
}
```

### Workspace-Specific Settings

For project-specific LongCat configuration, create `.vscode/settings.json`:

```json
{
  "claude-code.model": "LongCat-Flash-Thinking",
  "claude-code.maxTokens": 8192,
  "claude-code.temperature": 0.5
}
```

This overrides user settings only for this workspace.

### Switching Between Models Quickly

Create VS Code tasks for quick model switching:

`.vscode/tasks.json`:
```json
{
  "version": "2.0.0",
  "tasks": [
    {
      "label": "Switch to Flash-Chat",
      "type": "shell",
      "command": "echo 'Switched to LongCat-Flash-Chat'",
      "problemMatcher": []
    },
    {
      "label": "Switch to Flash-Thinking",
      "type": "shell",
      "command": "echo 'Switched to LongCat-Flash-Thinking'",
      "problemMatcher": []
    }
  ]
}
```

## Comparison: LongCat vs Official Claude

| Feature | LongCat (Free) | Official Claude API |
|---------|----------------|---------------------|
| Daily Free Tokens | 500,000 | Limited (varies) |
| API Compatibility | OpenAI + Anthropic | Anthropic only |
| Cost | Free tier available | Pay-as-you-go |
| Models | Flash-Chat, Flash-Thinking | Claude 3 Opus/Sonnet/Haiku |
| Rate Limits | Generous | Based on tier |
| Best For | Development, Learning | Production, Enterprise |

## Related Documentation

- [Claude Code Official Docs](https://docs.claude.com/en/docs/claude-code/ide-integrations)
- [Claude Code Extension Marketplace](https://marketplace.visualstudio.com/items?itemName=anthropic.claude-code)
- [LongCat API Documentation](https://api.longcat.chat)
- [Anthropic API Reference](https://docs.anthropic.com/claude/reference)
- [OpenAI API Reference](https://platform.openai.com/docs/api-reference)

## Support

### For Issues With:

**Claude Code Extension:**
- Visit [Anthropic Support](https://support.anthropic.com)
- GitHub: [anthropics/anthropic-sdk-python](https://github.com/anthropics/anthropic-sdk-python)

**LongCat API:**
- Contact LongCat support through their platform
- Check API status page for service updates

**This Integration:**
- Open an issue in the [Rust_ZPL repository](https://github.com/stden/Rust_ZPL/issues)
- Tag: `documentation`, `integration`

## FAQ

**Q: Can I use both Claude API and LongCat?**
A: Yes! You can switch between them by changing the `apiBaseUrl` setting.

**Q: Will my data be sent to LongCat?**
A: Yes, when using LongCat API endpoint, your prompts and code are processed by LongCat's servers. Review their privacy policy.

**Q: Does this work with other AI coding assistants?**
A: This guide is specific to Claude Code. Other extensions may have different configuration methods.

**Q: Can I use this in production?**
A: Review LongCat's terms of service for production use guidelines. The free tier has daily limits.

**Q: How do I get a LongCat API key?**
A: Visit [api.longcat.chat](https://api.longcat.chat) and create an account. API keys are available in your dashboard.

## Changelog

- **2025-10-15**: Initial documentation created with full Claude Code integration guide
