use super::*;
use pretty_assertions::assert_eq;

#[tokio::test]
async fn final_message_phase_survives_live_completion_and_replay() {
    for from_replay in [false, true] {
        for phase in [
            None,
            Some(MessagePhase::Commentary),
            Some(MessagePhase::FinalAnswer),
        ] {
            let (mut chat, mut rx, _ops) = make_chatwidget_manual(/*model_override*/ None).await;
            while rx.try_recv().is_ok() {}
            chat.on_agent_message_item_completed(
                AgentMessageItem {
                    id: "phase-review".into(),
                    content: vec![AgentMessageContent::Text {
                        text: "The final result.".into(),
                    }],
                    phase: phase.clone(),
                    memory_citation: None,
                    delivery: None,
                    questions: None,
                    moderation: None,
                },
                "turn-review",
                from_replay,
            );
            let mut completed = Vec::new();
            while let Ok(event) = rx.try_recv() {
                match event {
                    AppEvent::ConsolidateAgentMessage {
                        source,
                        phase: actual,
                        cwd,
                        inline_visualization_context,
                        scrollback_reflow,
                        ..
                    } => {
                        assert_eq!(actual, phase);
                        if actual == Some(MessagePhase::FinalAnswer) {
                            assert_eq!(
                                scrollback_reflow,
                                crate::app_event::ConsolidationScrollbackReflow::Required
                            );
                        }
                        completed.push(
                            history_cell::AgentMarkdownCell::new_with_inline_visualizations(
                                source,
                                &cwd,
                                inline_visualization_context,
                            )
                            .with_phase(actual)
                            .display_lines(/*width*/ 48),
                        );
                    }
                    AppEvent::InsertHistoryCell(cell) if from_replay => {
                        completed.push(cell.display_lines(/*width*/ 48))
                    }
                    _ => {}
                }
            }
            assert_eq!(completed.len(), 1);
            let text = lines_to_single_string(&completed[0]);
            assert_eq!(
                text,
                if phase == Some(MessagePhase::FinalAnswer) {
                    format!("{}\nThe final result.\n", "─".repeat(/*n*/ 48))
                } else {
                    "• The final result.\n".to_string()
                }
            );
        }
    }
}

#[tokio::test]
async fn final_message_color_is_used_for_replay() {
    let (mut chat, mut rx, _ops) = make_chatwidget_manual(/*model_override*/ None).await;
    let color = codex_config::types::FinalMessageColor::try_from("#89b4fa".to_string()).unwrap();
    chat.local_settings.tui.final_message_color = Some(color);
    while rx.try_recv().is_ok() {}
    chat.on_agent_message_item_completed(
        AgentMessageItem {
            id: "color-review".into(),
            content: vec![AgentMessageContent::Text {
                text: "Colored result.".into(),
            }],
            phase: Some(MessagePhase::FinalAnswer),
            memory_citation: None,
            delivery: None,
            questions: None,
            moderation: None,
        },
        "turn-color-review",
        /*from_replay*/ true,
    );
    let completed: Vec<_> = std::iter::from_fn(|| rx.try_recv().ok())
        .filter_map(|event| match event {
            AppEvent::InsertHistoryCell(cell) => Some(cell.display_lines(/*width*/ 48)),
            _ => None,
        })
        .collect();
    assert_eq!(completed.len(), 1);
    assert_eq!(
        completed[0][0].style.fg,
        Some(history_cell::final_message_color(Some(color)))
    );
}
