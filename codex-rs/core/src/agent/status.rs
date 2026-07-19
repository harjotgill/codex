use codex_protocol::protocol::AgentStatus;
use codex_protocol::protocol::EventMsg;
use codex_protocol::protocol::RolloutItem;

/// Derive the next agent status from a single emitted event.
/// Returns `None` when the event does not affect status tracking.
pub(crate) fn agent_status_from_event(msg: &EventMsg) -> Option<AgentStatus> {
    match msg {
        EventMsg::TurnStarted(_) => Some(AgentStatus::Running),
        EventMsg::TurnComplete(ev) => Some(AgentStatus::Completed(ev.last_agent_message.clone())),
        EventMsg::TurnAborted(ev) => match ev.reason {
            codex_protocol::protocol::TurnAbortReason::Interrupted
            | codex_protocol::protocol::TurnAbortReason::BudgetLimited => {
                Some(AgentStatus::Interrupted)
            }
            _ => Some(AgentStatus::Errored(format!("{:?}", ev.reason))),
        },
        EventMsg::Error(ev) => Some(AgentStatus::Errored(ev.message.clone())),
        EventMsg::ShutdownComplete => Some(AgentStatus::Shutdown),
        _ => None,
    }
}

/// Restore the last meaningful agent status from persisted rollout events.
///
/// `ShutdownComplete` describes the lifetime of the old in-memory session, not the outcome of its
/// last turn, so it must not replace a persisted completion result during resume. An unterminated
/// running turn cannot still be running after a process restart and is restored as interrupted.
pub(crate) fn agent_status_from_rollout(items: &[RolloutItem]) -> Option<AgentStatus> {
    let status = items.iter().rev().find_map(|item| match item {
        RolloutItem::EventMsg(EventMsg::ShutdownComplete) => None,
        RolloutItem::EventMsg(msg) => agent_status_from_event(msg),
        _ => None,
    });

    status.map(|status| match status {
        AgentStatus::Running => AgentStatus::Interrupted,
        status => status,
    })
}

pub(crate) fn is_final(status: &AgentStatus) -> bool {
    !matches!(
        status,
        AgentStatus::PendingInit | AgentStatus::Running | AgentStatus::Interrupted
    )
}
