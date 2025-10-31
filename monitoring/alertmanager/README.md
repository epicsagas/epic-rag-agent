# Alertmanager Configuration Guide

**Version**: 1.0.0  
**Last Updated**: 2025-10-31  
**Status**: Production Ready ✅

---

## 📋 Overview

Alertmanager handles alerts sent by Prometheus and routes them to the correct receivers (email, Slack, PagerDuty, etc.). It also handles:

- **Grouping**: Combining similar alerts
- **Inhibition**: Suppressing alerts based on other alerts
- **Silencing**: Temporarily muting specific alerts
- **Routing**: Directing alerts to appropriate channels

---

## 🚀 Quick Start

### 1. Configure Notification Channels

Edit `alertmanager.yml` and update the following:

**Email Configuration:**
```yaml
global:
  smtp_smarthost: 'smtp.gmail.com:587'
  smtp_from: 'your-alerts@yourdomain.com'
  smtp_auth_username: 'your-email@gmail.com'
  smtp_auth_password: 'your-app-password'  # Get from Gmail settings
```

**Slack Configuration:**
```yaml
global:
  slack_api_url: 'https://hooks.slack.com/services/YOUR/SLACK/WEBHOOK'
```

To get Slack webhook URL:
1. Go to https://api.slack.com/messaging/webhooks
2. Create a new Incoming Webhook
3. Copy the webhook URL

### 2. Update Receiver Email Addresses

In `alertmanager.yml`, update all email addresses:

```yaml
receivers:
  - name: 'team-ops'
    email_configs:
      - to: 'your-ops-team@yourdomain.com'  # ← Change this
  
  - name: 'critical-alerts'
    email_configs:
      - to: 'your-oncall@yourdomain.com'     # ← Change this
```

### 3. Update Slack Channels

```yaml
receivers:
  - name: 'team-ops'
    slack_configs:
      - channel: '#your-alerts-channel'  # ← Change this
```

### 4. Start Alertmanager

```bash
# Start with Docker Compose
docker-compose up -d alertmanager

# Check logs
docker-compose logs -f alertmanager

# Access Web UI
open http://localhost:9093
```

---

## 📊 Alert Routing

Alerts are routed based on labels:

| Category | Severity | Receiver | Channels |
|----------|----------|----------|----------|
| **Critical** | critical | critical-alerts | Email + Slack (urgent) |
| **Availability** | warning/critical | availability-alerts | Email + Slack |
| **Performance** | warning | performance-alerts | Slack only |
| **Errors** | warning/critical | error-alerts | Email + Slack |
| **Storage** | warning/critical | storage-alerts | Slack only |
| **SLA** | critical | sla-alerts | Email + Slack |
| **Monitoring** | warning | monitoring-alerts | Slack only |

---

## 🔕 Managing Alerts

### Viewing Active Alerts

```bash
# Web UI
open http://localhost:9093

# API
curl http://localhost:9093/api/v2/alerts
```

### Silencing an Alert

**Via Web UI:**
1. Go to http://localhost:9093
2. Click "Silence" button next to the alert
3. Set duration and comment
4. Click "Create"

**Via API:**
```bash
# Silence all alerts from epic-rag-gateway for 1 hour
curl -X POST http://localhost:9093/api/v2/silences \
  -H "Content-Type: application/json" \
  -d '{
    "matchers": [
      {"name": "job", "value": "epic-rag-gateway", "isRegex": false}
    ],
    "startsAt": "2025-10-31T00:00:00Z",
    "endsAt": "2025-10-31T01:00:00Z",
    "createdBy": "admin",
    "comment": "Planned maintenance"
  }'
```

### Testing Alert Notifications

```bash
# Generate a test alert in Prometheus
curl -X POST http://localhost:9090/api/v1/alerts \
  -H "Content-Type: application/json" \
  -d '[{
    "labels": {
      "alertname": "TestAlert",
      "severity": "warning",
      "job": "test"
    },
    "annotations": {
      "summary": "This is a test alert",
      "description": "Testing Alertmanager notification routing"
    }
  }]'
```

---

## 🎯 Customizing Routes

### Add a New Route

Edit `alertmanager.yml`:

```yaml
route:
  routes:
    # Add your custom route
    - match:
        team: 'data-science'
      receiver: 'data-science-team'
      group_wait: 1m
      group_interval: 5m
      repeat_interval: 4h
```

Then add the receiver:

```yaml
receivers:
  - name: 'data-science-team'
    email_configs:
      - to: 'data-science@yourdomain.com'
    slack_configs:
      - channel: '#data-science-alerts'
```

### Route by Time of Day

```yaml
time_intervals:
  - name: 'business-hours'
    time_intervals:
      - times:
        - start_time: '09:00'
          end_time: '17:00'
        weekdays: ['monday:friday']

route:
  routes:
    - match:
        severity: 'warning'
      mute_time_intervals:
        - 'business-hours'
```

---

## 📧 Email Templates

Custom email templates are in `templates/slack.tmpl`.

### Customize Email Format

Edit `templates/slack.tmpl` and modify the `email.default.html` template.

### Test Email Template

```bash
# Reload Alertmanager configuration
curl -X POST http://localhost:9093/-/reload
```

---

## 🔔 Slack Integration

### Slack Channel Naming Convention

- `#epic-rag-alerts` - All alerts (default)
- `#epic-rag-critical` - Critical alerts only
- `#epic-rag-availability` - Service up/down
- `#epic-rag-performance` - Performance degradation
- `#epic-rag-errors` - Error rates
- `#epic-rag-storage` - Storage backend issues
- `#epic-rag-sla` - SLA violations
- `#epic-rag-monitoring` - Monitoring system health

### Slack Message Format

Messages include:
- Alert name and status
- Summary and description
- Severity level
- Affected service
- Links to Grafana and Prometheus
- Action buttons

---

## 🛠️ Advanced Configuration

### PagerDuty Integration

Add to `alertmanager.yml`:

```yaml
receivers:
  - name: 'critical-alerts'
    pagerduty_configs:
      - routing_key: 'YOUR_PAGERDUTY_KEY'
        description: '{{ .CommonAnnotations.summary }}'
        severity: '{{ .CommonLabels.severity }}'
```

### Webhook Integration

For custom integrations:

```yaml
receivers:
  - name: 'webhook-receiver'
    webhook_configs:
      - url: 'http://your-service/alerts'
        send_resolved: true
```

### Microsoft Teams

```yaml
receivers:
  - name: 'teams-alerts'
    webhook_configs:
      - url: 'YOUR_TEAMS_WEBHOOK_URL'
        send_resolved: true
```

---

## 📊 Monitoring Alertmanager

Alertmanager exposes metrics at `http://localhost:9093/metrics`:

- `alertmanager_alerts` - Total number of alerts
- `alertmanager_alerts_received_total` - Alerts received
- `alertmanager_notifications_total` - Notifications sent
- `alertmanager_notification_latency_seconds` - Notification latency

Add to Prometheus scrape config (already configured):

```yaml
- job_name: 'alertmanager'
  static_configs:
    - targets: ['alertmanager:9093']
```

---

## 🐛 Troubleshooting

### Alerts Not Sending

1. **Check Alertmanager is receiving alerts:**
   ```bash
   curl http://localhost:9093/api/v2/alerts
   ```

2. **Check Alertmanager logs:**
   ```bash
   docker-compose logs alertmanager
   ```

3. **Verify Prometheus is connected:**
   ```bash
   curl http://localhost:9090/api/v1/alertmanagers
   ```

### Email Not Working

1. **Verify SMTP settings:**
   - Check `smtp_smarthost`, `smtp_auth_username`, `smtp_auth_password`
   - For Gmail: Use App Password, not your regular password
   - Enable "Less secure app access" (if using Gmail)

2. **Test SMTP connection:**
   ```bash
   telnet smtp.gmail.com 587
   ```

### Slack Not Working

1. **Verify webhook URL:**
   - Test webhook manually:
   ```bash
   curl -X POST YOUR_SLACK_WEBHOOK_URL \
     -H 'Content-Type: application/json' \
     -d '{"text":"Test message"}'
   ```

2. **Check Slack app permissions:**
   - Webhook must have `chat:write` permission

### Alerts Grouped Incorrectly

Check `group_by` configuration in routes:

```yaml
route:
  group_by: ['alertname', 'job', 'severity']  # Adjust these
```

---

## 📚 Best Practices

### 1. Alert Fatigue Prevention

- Set appropriate `repeat_interval` (don't spam)
- Use inhibition rules to suppress related alerts
- Group related alerts together
- Set meaningful `group_wait` and `group_interval`

### 2. Notification Channels

- **Critical alerts** → Email + Slack + PagerDuty
- **Warning alerts** → Slack only
- **Info alerts** → Slack (low-priority channel)

### 3. Runbooks

Include runbook URLs in alert annotations:

```yaml
annotations:
  runbook_url: "https://wiki.yourdomain.com/runbooks/{{ .Labels.alertname }}"
```

### 4. Testing

- Test all notification channels regularly
- Create test alerts to verify routing
- Document escalation procedures

### 5. Security

- Store credentials in environment variables
- Use secrets management (Vault, AWS Secrets Manager)
- Restrict Alertmanager API access

---

## 📖 References

- [Alertmanager Documentation](https://prometheus.io/docs/alerting/latest/alertmanager/)
- [Configuration Examples](https://github.com/prometheus/alertmanager/tree/main/doc/examples)
- [Notification Template Reference](https://prometheus.io/docs/alerting/latest/notifications/)

---

## 🔄 Configuration Reload

After making changes:

```bash
# Reload configuration without restart
curl -X POST http://localhost:9093/-/reload

# Or restart container
docker-compose restart alertmanager
```

---

**Maintainer**: DevOps Team  
**Support**: ops-team@yourdomain.com  
**Status**: Production Ready ✅

