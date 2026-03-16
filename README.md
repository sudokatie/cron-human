# cron-human

Bidirectional cron expression translator. Because nobody remembers what `*/15 9-17 * * 1-5` means three months later.

## Why This Exists?

Cron syntax is write-only code. You write it once, forget it, then spend 20 minutes googling "cron syntax" every time you need to change it. This tool exists so you can stop pretending you remember the field order.

Works both directions:
- Natural language to cron: `"every weekday at 9am"` becomes `0 9 * * 1-5`
- Cron to natural language: `0 9 * * 1-5` becomes `"Every weekday at 9:00 AM"`

## Features

- Auto-detects whether you gave it cron or English (you're welcome)
- Shows next run times so you can verify it does what you think
- Validates expressions and warns about edge cases (February 30th, anyone?)
- Explains expressions field-by-field for when you're debugging someone else's mess
- JSON output for scripting

## Installation

```bash
cargo install cron-human
```

Or build from source:
```bash
git clone https://github.com/sudokatie/cron-human
cd cron-human
cargo build --release
```

## Quick Start

```bash
# Natural language to cron
cron-human "every weekday at 9am"
# Output: 0 9 * * 1-5

# Cron to natural language
cron-human "0 9 * * 1-5"
# Output: Every weekday at 9:00 AM

# Show next 5 runs
cron-human next "0 9 * * 1-5"
# Output:
# Next 5 runs:
#   Mon Feb 24 2026 09:00:00
#   Tue Feb 25 2026 09:00:00
#   ...
```

## Commands

### Auto-detect (default)
```bash
cron-human "every 15 minutes"        # -> */15 * * * *
cron-human "*/15 * * * *"            # -> Every 15 minutes
```

### Explicit commands
```bash
cron-human parse "every day at noon"
cron-human english "0 12 * * *"
cron-human next "0 9 * * 1-5" --count 10
cron-human until "0 9 * * 1-5"
cron-human validate "60 9 * * *"      # Catches invalid minute
cron-human explain "*/15 9-17 * * 1-5"
cron-human diff "0 9 * * 1-5" "0 9 * * *"
```

### Options
```
--timezone, -z    Timezone for calculations (e.g., "America/New_York")
--24h             Use 24-hour time format
--json            Output as JSON
--quiet, -q       Minimal output
```

## Natural Language Patterns

The parser understands:

**Frequencies:**
- `every minute`, `every 5 minutes`, `every hour`
- `daily`, `weekly`, `monthly`, `yearly`
- `twice daily`, `every other day`

**Times:**
- `at 9am`, `at 9:30pm`, `at 14:30`
- `at noon`, `at midnight`
- `between 9am and 5pm`
- `during business hours`

**Days:**
- `every monday`, `on tuesdays and thursdays`
- `every weekday`, `on weekends`
- `on the 1st`, `on the 15th`

**Combinations:**
- `every weekday at 9am`
- `every monday and wednesday at 3pm`
- `every 15 minutes during business hours`

## Cron Field Reference

```
┌───────────── minute (0-59)
│ ┌───────────── hour (0-23)
│ │ ┌───────────── day of month (1-31)
│ │ │ ┌───────────── month (1-12 or jan-dec)
│ │ │ │ ┌───────────── day of week (0-7 or sun-sat)
│ │ │ │ │
* * * * *
```

**Special characters:**
- `*` - any value
- `*/N` - every N (e.g., `*/15` = every 15)
- `N-M` - range (e.g., `9-17` = 9 through 17)
- `N,M` - list (e.g., `1,3,5` = Mon, Wed, Fri)

## Examples

```bash
# Every 15 minutes during business hours on weekdays
cron-human "every 15 minutes between 9am and 5pm on weekdays"
# Output: */15 9-17 * * 1-5

# What does this cron actually do?
cron-human explain "0 */2 1,15 * *"
# Output: (detailed field breakdown)

# When does this run next?
cron-human next "0 9 * * 1" --count 3
# Output:
# Next 3 runs:
#   Mon Feb 24 2026 09:00:00
#   Mon Mar 03 2026 09:00:00
#   Mon Mar 10 2026 09:00:00

# Validate with strict warnings
cron-human validate --strict "0 9 31 2 *"
# Output: Valid: On the 31st at 9:00 AM, in February
# Warning: February never has 31 days - this schedule will skip February
```

## JSON Output

For scripting and integration:

```bash
cron-human --json "every weekday at 9am"
```
```json
{
  "input": "every weekday at 9am",
  "cron": "0 9 * * 1-5",
  "english": "Every weekday at 9:00 AM"
}
```

## Limitations

- Standard 5-field cron only (no seconds, no year)
- No `L` (last day), `W` (weekday), or `#` (nth weekday) - those are vendor extensions
- English parsing is best-effort; complex or ambiguous phrases may need adjustment

## License

MIT

## Author

Katie

---

*Stop googling cron syntax. Life's too short.*
