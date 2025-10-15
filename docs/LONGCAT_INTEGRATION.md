# LongCat AI Integration for Claude Code

This document describes how to integrate LongCat AI models as an alternative AI provider for the Claude Code VS Code extension.

## About LongCat

**LongCat** is an AI service that provides OpenAI-compatible and Anthropic-compatible APIs with the following features:

- **Daily Free Quota**: 500,000 tokens per account, refreshed at midnight (Beijing Time)
- **Compatible APIs**: Both OpenAI and Anthropic API formats
- **Available Models**:
  - `LongCat-Flash-Chat` - High-performance general-purpose chat model
  - `LongCat-Flash-Thinking` - Deep-thinking model

## API Endpoints

- **OpenAI Format**: `https://api.longcat.chat/openai`
- **Anthropic Format**: `https://api.longcat.chat/anthropic`

## Quick Integration Examples

### OpenAI API Format

#### Python with requests

```python
import requests

url = "https://api.longcat.chat/openai/v1/chat/completions"
headers = {
    "Authorization": "Bearer YOUR_APP_KEY",
    "Content-Type": "application/json"
}

data = {
    "model": "LongCat-Flash-Chat",
    "messages": [
        {"role": "user", "content": "Hello, please introduce yourself."}
    ],
    "max_tokens": 1000,
    "temperature": 0.7
}

response = requests.post(url, headers=headers, json=data)
print(response.json())
```

#### Python with OpenAI SDK

```python
from openai import OpenAI

client = OpenAI(
    api_key="YOUR_APP_KEY",
    base_url="https://api.longcat.chat/openai"
)

response = client.chat.completions.create(
    model="LongCat-Flash-Chat",
    messages=[
        {"role": "user", "content": "Hello!"}
    ],
    max_tokens=1000
)

print(response.choices[0].message.content)
```

#### cURL Example (OpenAI Format)

```bash
curl -X POST https://api.longcat.chat/openai/v1/chat/completions \
  -H "Authorization: Bearer YOUR_APP_KEY" \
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
    api_key="Authorization: Bearer YOUR_APP_KEY",
    base_url="https://api.longcat.chat/anthropic/",
    default_headers={
        "Content-Type": "application/json",
        "Authorization": "Bearer YOUR_APP_KEY",
    }
)

response = client.messages.create(
    model="LongCat-Flash-Chat",
    max_tokens=1000,
    messages=[
        {"role": "user", "content": "Hello!"}
    ]
)

print(response.content[0].text)
```

#### cURL Example (Anthropic Format)

```bash
curl -X POST https://api.longcat.chat/anthropic/v1/messages \
  -H "Authorization: Bearer YOUR_APP_KEY" \
  -H "Content-Type": "application/json" \
  -H "anthropic-version: 2023-06-01" \
  -d '{
    "model": "LongCat-Flash-Chat",
    "max_tokens": 1000,
    "messages": [{"role": "user", "content": "Hello!"}]
  }'
```

## Configuring Claude Code Extension

### Method 1: Custom API Endpoint (Recommended)

Since Claude Code extension supports custom API endpoints, you can configure it to use LongCat:

1. Open VS Code Settings (`Ctrl+,` or `Cmd+,`)
2. Search for "Claude Code"
3. Find the API endpoint configuration
4. Set the custom base URL to: `https://api.longcat.chat/anthropic`
5. Add your LongCat API key

### Method 2: Environment Variables

Set environment variables before launching VS Code:

```bash
export ANTHROPIC_API_KEY="YOUR_LONGCAT_API_KEY"
export ANTHROPIC_BASE_URL="https://api.longcat.chat/anthropic"
code .
```

### Method 3: Configuration File

Create or edit the Claude Code configuration file (usually in `~/.config/Code/User/settings.json`):

```json
{
  "claude-code.apiKey": "YOUR_LONGCAT_API_KEY",
  "claude-code.apiEndpoint": "https://api.longcat.chat/anthropic",
  "claude-code.model": "LongCat-Flash-Chat"
}
```

## Usage Tips

1. **Free Quota**: Each account gets 500,000 free tokens daily
2. **Token Reset**: Quota resets at midnight Beijing Time
3. **Model Selection**:
   - Use `LongCat-Flash-Chat` for general tasks and fast responses
   - Use `LongCat-Flash-Thinking` for complex reasoning and analysis
4. **Rate Limits**: Unused quota from previous day will be cleared and won't roll over

## Troubleshooting

### Authentication Issues
- Ensure your API key is correctly formatted: `Bearer YOUR_APP_KEY`
- Check that the API key is active and not expired

### Connection Issues
- Verify the base URL is set correctly
- Check your network connection and firewall settings

### Model Not Found
- Ensure you're using the correct model name:
  - `LongCat-Flash-Chat` (not `longcat-flash-chat`)
  - `LongCat-Flash-Thinking` (not `longcat-flash-thinking`)

## API Quota Management

Monitor your daily usage:
- Free quota: 500,000 tokens/day
- Quota refresh: Midnight (Beijing Time)
- No rollover: Unused tokens are cleared daily

## Security Best Practices

1. Never commit API keys to version control
2. Use environment variables or secure credential storage
3. Rotate API keys regularly
4. Monitor usage for unexpected activity

## Related Documentation

- [Claude Code Official Docs](https://docs.claude.com/en/docs/claude-code/ide-integrations)
- [LongCat API Documentation](https://api.longcat.chat)
- [VS Code Extension Marketplace](https://marketplace.visualstudio.com/items?itemName=anthropic.claude-code)

## Support

For issues with:
- **Claude Code Extension**: Visit [Anthropic Support](https://support.anthropic.com)
- **LongCat API**: Contact LongCat support through their platform
- **This Integration**: Open an issue in the Rust_ZPL repository
