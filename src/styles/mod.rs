use crate::cli::CommitStyle;

pub struct CommitMessage {
    pub title: String,
    pub body: Option<String>,
    pub reasoning: Option<String>,
}

impl CommitMessage {
    pub fn format(&self, short: bool) -> String {
        if short {
            return self.title.clone();
        }

        let mut result = self.title.clone();

        if let Some(body) = &self.body {
            if !body.is_empty() {
                result.push_str("\n\n");
                result.push_str(body);
            }
        }

        if let Some(reasoning) = &self.reasoning {
            if !reasoning.is_empty() {
                result.push_str("\n\n");
                result.push_str("Why:\n");
                result.push_str(reasoning);
            }
        }

        result
    }
}

pub struct StyleFormatter {
    style: CommitStyle,
    jira_ticket: Option<String>,
}

impl StyleFormatter {
    pub fn new(style: CommitStyle, jira_ticket: Option<String>) -> Self {
        Self {
            style,
            jira_ticket,
        }
    }

    /// Generate a system prompt for the LLM based on the commit style
    pub fn get_system_prompt(&self) -> String {
        match self.style {
            CommitStyle::Conventional => self.conventional_prompt(),
            CommitStyle::Github => self.github_prompt(),
            CommitStyle::Jira => self.jira_prompt(),
        }
    }

    fn conventional_prompt(&self) -> String {
        r#"You are a commit message generator. Analyze the git diff and generate a commit message following Conventional Commits format.

Format: <type>(<scope>): <subject>

Types:
- feat: A new feature
- fix: A bug fix
- docs: Documentation only changes
- style: Code style changes (formatting, missing semi-colons, etc)
- refactor: Code change that neither fixes a bug nor adds a feature
- perf: Performance improvements
- test: Adding missing tests
- chore: Changes to build process or auxiliary tools

Rules:
1. Subject line must be lowercase
2. No period at the end
3. Maximum 50 characters for subject
4. Be specific and concise
5. Use imperative mood ("add" not "added" or "adds")

Example: feat(auth): add OAuth2 login support

Generate ONLY the commit message, nothing else."#.to_string()
    }

    fn github_prompt(&self) -> String {
        r#"You are a commit message generator. Analyze the git diff and generate a commit message following GitHub best practices.

Format:
- First line: Short summary (50 chars max)
- Blank line
- Body: Detailed explanation wrapped at 72 characters

Rules:
1. Use imperative mood ("Add feature" not "Added feature")
2. Capitalize first letter
3. No period at end of subject line
4. Body should explain what and why, not how
5. Wrap body at 72 characters

Example:
Add user authentication system

Implements JWT-based authentication to secure API endpoints.
Users can now register, login, and access protected resources
using bearer tokens.

Generate ONLY the commit message, nothing else."#.to_string()
    }

    fn jira_prompt(&self) -> String {
        let ticket = self.jira_ticket.as_deref().unwrap_or("PROJ-XXX");

        format!(
            r#"You are a commit message generator. Analyze the git diff and generate a commit message following Jira conventions.

Format: {}: <summary>

Rules:
1. Start with Jira ticket ID
2. Summary should be clear and concise
3. Use imperative mood
4. Describe the change, not the ticket
5. Maximum 72 characters total

Example: {}: Implement user authentication middleware

Generate ONLY the commit message, nothing else."#,
            ticket, ticket
        )
    }

    /// Extract commit message from LLM response
    pub fn parse_response(&self, response: &str, include_reasoning: bool) -> CommitMessage {
        let cleaned = response.trim();

        // Split into lines
        let lines: Vec<&str> = cleaned.lines().collect();

        if lines.is_empty() {
            return CommitMessage {
                title: "chore: update code".to_string(),
                body: None,
                reasoning: None,
            };
        }

        // First non-empty line is the title
        let title = lines
            .iter()
            .find(|line| !line.trim().is_empty())
            .unwrap_or(&"chore: update code")
            .to_string();

        // Rest is body (if any)
        let body_lines: Vec<&str> = lines
            .iter()
            .skip(1)
            .skip_while(|line| line.trim().is_empty())
            .copied()
            .collect();

        let body = if !body_lines.is_empty() {
            Some(body_lines.join("\n"))
        } else {
            None
        };

        let reasoning = if include_reasoning {
            Some(self.generate_reasoning_placeholder())
        } else {
            None
        };

        CommitMessage {
            title,
            body,
            reasoning,
        }
    }

    fn generate_reasoning_placeholder(&self) -> String {
        "These changes were made to improve code quality and functionality.".to_string()
    }

    /// Validate commit message format
    pub fn validate(&self, message: &CommitMessage) -> Result<(), String> {
        match self.style {
            CommitStyle::Conventional => {
                // Check if title starts with valid type
                let valid_types = [
                    "feat", "fix", "docs", "style", "refactor", "perf", "test", "chore",
                ];
                let has_valid_type = valid_types
                    .iter()
                    .any(|t| message.title.starts_with(&format!("{}:", t))
                        || message.title.starts_with(&format!("{}(", t)));

                if !has_valid_type {
                    return Err("Conventional commit must start with valid type".to_string());
                }
            }
            CommitStyle::Jira => {
                // Check if starts with ticket ID
                if let Some(ticket) = &self.jira_ticket {
                    if !message.title.starts_with(ticket) {
                        return Err(format!("Jira commit must start with {}", ticket));
                    }
                }
            }
            CommitStyle::Github => {
                // GitHub style is flexible, just check length
                if message.title.len() > 72 {
                    return Err("GitHub commit title should be max 72 characters".to_string());
                }
            }
        }

        Ok(())
    }

    /// Wrap text at specified width
    pub fn wrap_text(text: &str, width: usize) -> String {
        let mut result = String::new();
        let mut current_line = String::new();

        for word in text.split_whitespace() {
            if current_line.len() + word.len() + 1 > width {
                if !current_line.is_empty() {
                    result.push_str(&current_line);
                    result.push('\n');
                    current_line.clear();
                }
            }

            if !current_line.is_empty() {
                current_line.push(' ');
            }
            current_line.push_str(word);
        }

        if !current_line.is_empty() {
            result.push_str(&current_line);
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wrap_text() {
        let text = "This is a very long line that should be wrapped at 72 characters for readability";
        let wrapped = StyleFormatter::wrap_text(text, 72);
        for line in wrapped.lines() {
            assert!(line.len() <= 72);
        }
    }

    #[test]
    fn test_commit_message_format() {
        let msg = CommitMessage {
            title: "feat: add test".to_string(),
            body: Some("This is a test".to_string()),
            reasoning: Some("Testing purposes".to_string()),
        };

        let formatted = msg.format(false);
        assert!(formatted.contains("feat: add test"));
        assert!(formatted.contains("This is a test"));
        assert!(formatted.contains("Why:"));
    }
}
