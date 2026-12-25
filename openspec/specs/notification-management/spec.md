# notification-management Specification

## Purpose
TBD - created by archiving change alerter-swift-wrapper. Update Purpose after archive.
## Requirements
### Requirement: Remove notifications by group ID
The library SHALL provide a method to remove a notification by its group ID.

#### Scenario: Remove specific group
- **WHEN** the user calls `Alerter::remove("my-group")`
- **THEN** the notification with group ID "my-group" is removed from the notification center

### Requirement: Remove notifications by group ID and sender
The library SHALL provide a method to remove a notification by its group ID and the sender bundle ID it was sent with.

#### Scenario: Remove a custom sender's group
- **WHEN** the user calls `Alerter::remove_as("my-group", "fr.vjeantet.alerter")`
- **THEN** alerter is run with `--remove my-group --sender fr.vjeantet.alerter`

### Requirement: List notifications by group ID and sender
The library SHALL provide a method to list notifications that passes a sender bundle ID to alerter, and SHALL document that alerter only lists notifications sent as `fr.vjeantet.alerter`, whatever sender is passed.

#### Scenario: List with a sender
- **WHEN** the user calls `Alerter::list_as("my-group", "fr.vjeantet.alerter")`
- **THEN** alerter is run with `--list my-group --sender fr.vjeantet.alerter`

### Requirement: List notifications by group ID
The library SHALL provide a method to list notifications by group ID, or list all notifications.

#### Scenario: List specific group
- **WHEN** the user calls `Alerter::list("my-group")`
- **THEN** the method returns information about notifications in the "my-group" group

#### Scenario: List all notifications
- **WHEN** the user calls `Alerter::list("ALL")`
- **THEN** the method returns information about all active notifications

