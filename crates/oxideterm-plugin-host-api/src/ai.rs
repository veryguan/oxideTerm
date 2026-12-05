// Copyright (C) 2026 AnalyseDeCircuit
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashMap;

use oxideterm_plugin_protocol as plugin_runtime;
use serde_json::{Value, json};

use crate::app::native_plugin_ai_catalog_summary;

// AI host APIs expose sanitized conversation snapshots only; provider secrets,
// tool messages, and backend-only state stay outside the plugin contract.
pub fn native_plugin_ai_response(
    call: plugin_runtime::PluginHostCall,
    snapshot: &Value,
) -> plugin_runtime::PluginResponse {
    let request_id = call.request_id.clone();
    match call.method.as_str() {
        "getConversations" => plugin_runtime::PluginResponse::ok(
            request_id,
            snapshot
                .get("conversations")
                .cloned()
                .unwrap_or_else(|| json!([])),
        ),
        "getMessages" => {
            let Some(conversation_id) = call.args.get("conversationId").and_then(Value::as_str)
            else {
                return plugin_runtime::PluginResponse::error(
                    request_id,
                    plugin_runtime::PluginError::protocol(
                        "invalid_ai_conversation",
                        "ai.getMessages requires args.conversationId",
                    ),
                );
            };
            let messages = snapshot
                .get("messagesByConversation")
                .and_then(|messages| messages.get(conversation_id))
                .cloned()
                .unwrap_or_else(|| json!([]));
            plugin_runtime::PluginResponse::ok(request_id, messages)
        }
        "getActiveProvider" => plugin_runtime::PluginResponse::ok(
            request_id,
            snapshot
                .get("activeProvider")
                .cloned()
                .unwrap_or(Value::Null),
        ),
        "getAvailableModels" => plugin_runtime::PluginResponse::ok(
            request_id,
            snapshot
                .get("availableModels")
                .cloned()
                .unwrap_or_else(|| json!([])),
        ),
        "getCatalog" => plugin_runtime::PluginResponse::ok(
            request_id,
            native_plugin_ai_catalog_summary(snapshot),
        ),
        "onMessage" => plugin_runtime::PluginResponse::error(
            request_id,
            plugin_runtime::PluginError::runtime(
                "plugin_ai_subscription_bridge",
                "AI subscriptions are registered through the runtime event bridge",
            ),
        ),
        "createConversation" | "cancelGeneration" | "clearConversations" => {
            plugin_runtime::PluginResponse::ok(request_id, json!({ "queued": true }))
        }
        "selectConversation" | "deleteConversation" => {
            if call
                .args
                .get("conversationId")
                .and_then(Value::as_str)
                .is_some_and(|id| !id.trim().is_empty())
            {
                plugin_runtime::PluginResponse::ok(request_id, json!({ "queued": true }))
            } else {
                plugin_runtime::PluginResponse::error(
                    request_id,
                    plugin_runtime::PluginError::protocol(
                        "invalid_ai_conversation",
                        format!("ai.{} requires non-empty args.conversationId", call.method),
                    ),
                )
            }
        }
        "sendMessage" => {
            if call
                .args
                .get("content")
                .and_then(Value::as_str)
                .is_some_and(|content| !content.trim().is_empty())
            {
                plugin_runtime::PluginResponse::ok(request_id, json!({ "queued": true }))
            } else {
                plugin_runtime::PluginResponse::error(
                    request_id,
                    plugin_runtime::PluginError::protocol(
                        "invalid_ai_message",
                        "ai.sendMessage requires non-empty args.content",
                    ),
                )
            }
        }
        method => plugin_runtime::PluginResponse::error(
            request_id,
            plugin_runtime::PluginError::protocol(
                "unknown_ai_method",
                format!("Unknown ai.{method} host API"),
            ),
        ),
    }
}

pub fn native_plugin_ai_message_count_map(snapshot: &Value) -> HashMap<String, usize> {
    snapshot
        .get("conversations")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|conversation| {
            let id = conversation.get("id").and_then(Value::as_str)?;
            let count = conversation
                .get("messageCount")
                .and_then(Value::as_u64)
                .unwrap_or_default() as usize;
            Some((id.to_string(), count))
        })
        .collect()
}

pub fn native_plugin_ai_new_message_events(
    snapshot: &Value,
    previous_counts: &HashMap<String, usize>,
) -> Vec<Value> {
    let Some(conversations) = snapshot.get("conversations").and_then(Value::as_array) else {
        return Vec::new();
    };
    conversations
        .iter()
        .filter_map(|conversation| {
            let conversation_id = conversation.get("id").and_then(Value::as_str)?;
            let count = conversation
                .get("messageCount")
                .and_then(Value::as_u64)
                .unwrap_or_default() as usize;
            if count
                <= previous_counts
                    .get(conversation_id)
                    .copied()
                    .unwrap_or_default()
            {
                return None;
            }
            let message = snapshot
                .get("messagesByConversation")
                .and_then(|messages| messages.get(conversation_id))
                .and_then(Value::as_array)
                .and_then(|messages| messages.last())?;
            Some(json!({
                "conversationId": conversation_id,
                "messageId": message.get("id").and_then(Value::as_str).unwrap_or_default(),
                "role": message.get("role").and_then(Value::as_str).unwrap_or_default(),
            }))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_response_exposes_models_without_conversation_or_provider_identity() {
        let snapshot = json!({
            "activeProvider": {
                "type": "openai-compatible",
                "displayName": "Private provider account",
                "token": "secret-token",
            },
            "availableModels": ["model-a", "model-b"],
            "conversations": [{ "title": "Private conversation" }],
            "messagesByConversation": {
                "conversation-1": [{ "content": "private prompt" }],
            },
        });
        let response = native_plugin_ai_response(
            plugin_runtime::PluginHostCall {
                request_id: "ai.getCatalog".to_string(),
                namespace: "ai".to_string(),
                method: "getCatalog".to_string(),
                args: Value::Null,
            },
            &snapshot,
        );
        let plugin_runtime::PluginResponseResult::Ok { value } = response.result else {
            panic!("AI catalog should return safe metadata");
        };

        assert_eq!(value["activeProviderType"], json!("openai-compatible"));
        assert_eq!(value["availableModels"], json!(["model-a", "model-b"]));
        let serialized = value.to_string();
        assert!(!serialized.contains("Private provider account"));
        assert!(!serialized.contains("secret-token"));
        assert!(!serialized.contains("Private conversation"));
        assert!(!serialized.contains("private prompt"));
    }
}
