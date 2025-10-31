# Quick Start: Alertmanager Setup

**Time Required**: 5-10 minutes  
**Prerequisites**: Docker Compose running

---

## 🚀 3-Step Setup

### Step 1: Configure Email (Optional)

If you want email notifications:

```bash
# Edit Alertmanager config
vim monitoring/alertmanager/alertmanager.yml

# Update these lines:
# global:
#   smtp_smarthost: 'smtp.gmail.com:587'
#   smtp_auth_username: 'your-email@gmail.com'
#   smtp_auth_password: 'your-app-password'
```

**For Gmail**:
1. Go to Google Account → Security
2. Enable 2-Factor Authentication
3. Generate App Password
4. Use that password (not your regular password)

### Step 2: Configure Slack (Optional)

If you want Slack notifications:

```bash
# Get Slack Webhook URL:
# 1. Go to https://api.slack.com/messaging/webhooks
# 2. Create a new app
# 3. Enable Incoming Webhooks
# 4. Copy the webhook URL

# Update alertmanager.yml:
# global:
#   slack_api_url: 'https://hooks.slack.com/services/YOUR/WEBHOOK/URL'
```

### Step 3: Start Alertmanager

```bash
# Start Alertmanager
docker-compose up -d alertmanager

# Check logs
docker-compose logs -f alertmanager

# Access Web UI
open http://localhost:9093
```

---

## ✅ Verify Setup

### 1. Check Prometheus Connection

```bash
# Should show alertmanager target
curl http://localhost:9090/api/v1/alertmanagers
```

### 2. View Active Alerts

```bash
# Check for any active alerts
curl http://localhost:9093/api/v2/alerts
```

### 3. Test Notification (Optional)

```bash
# Send a test alert
curl -X POST http://localhost:9093/api/v2/silences \
  -H "Content-Type: application/json" \
  -d '{
    "matchers": [{"name": "alertname", "value": "TestAlert", "isRegex": false}],
    "startsAt": "'$(date -u +%Y-%m-%dT%H:%M:%SZ)'",
    "endsAt": "'$(date -u -d '+1 hour' +%Y-%m-%dT%H:%M:%SZ)'",
    "createdBy": "test",
    "comment": "Testing Alertmanager setup"
  }'
```

---

## 🎯 What's Next?

### Minimal Setup (No Notifications)
You can use Alertmanager without email/Slack:
- Just start it with `docker-compose up -d alertmanager`
- View alerts in the Web UI at http://localhost:9093
- Configure notifications later when ready

### Full Setup (With Notifications)
1. Configure Email and/or Slack
2. Update receiver email addresses
3. Test notifications
4. Monitor `#epic-rag-alerts` channel

---

## 📚 Learn More

- **Full Configuration Guide**: `monitoring/alertmanager/README.md`
- **Alert Rules**: `monitoring/prometheus/alerts.yml`
- **Security Setup**: `SECURITY.md`

---

## 🐛 Common Issues

### "Connection Refused" Error
```bash
# Make sure Prometheus is running
docker-compose ps prometheus

# Restart Prometheus
docker-compose restart prometheus
```

### Emails Not Sending
- Check SMTP settings are correct
- For Gmail: Use App Password, not regular password
- Check Alertmanager logs: `docker-compose logs alertmanager`

### Slack Not Working
- Verify webhook URL is correct
- Test webhook directly:
  ```bash
  curl -X POST YOUR_WEBHOOK_URL \
    -H 'Content-Type: application/json' \
    -d '{"text":"Test"}'
  ```

---

**That's it!** 🎉 Alertmanager is now routing your alerts!

