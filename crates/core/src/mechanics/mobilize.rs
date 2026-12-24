//! Mobilize (rule 702.181): a triggered ability, built from
//! `Trigger::attacks` and existing effects; nothing in the engine knows
//! about it. Its effect, `Effect::mobilize`, creates 1/1 red Warrior tokens
//! tapped (110.5b: they never "become tapped") and puts them into combat
//! attacking (508.4: they never "attacked", so no attack trigger sees
//! them), then creates a delayed triggered ability that sacrifices them at
//! the beginning of the next end step (603.7a; 603.7c: "them" are the
//! tokens created, fixed as it's created). Each instance is its own
//! triggered ability, so several trigger separately (603.2).

use crate::ability::{Ability, Trigger};
use crate::card::OracleId;
use crate::effect::{Amount, Effect, Objects, PlayerRef};
use crate::registry;
use crate::state::DelayedAt;
use crate::target::ObjectFilter;

/// The 1/1 red Warrior creature token's oracle id
/// (`cards::token_ids::WARRIOR`; the test suite checks they agree). Its
/// definition is with the other tokens, in the cards crate.
pub const WARRIOR: OracleId = OracleId::from_static("7217090a-e420-4c17-ad47-f92cc3ae9190");

/// The reminder text's tail ("create three tapped and attacking 1/1 red
/// Warrior creature tokens. Sacrifice them ...") for `count` tokens.
fn reminder(count: &str) -> String {
    if count == "1" {
        "Whenever this creature attacks, create a tapped and attacking 1/1 red Warrior creature token. Sacrifice it at the beginning of the next end step.".to_string()
    } else {
        format!(
            "Whenever this creature attacks, create {count} tapped and attacking 1/1 red Warrior creature tokens. Sacrifice them at the beginning of the next end step."
        )
    }
}

impl Effect {
    /// The effect of mobilize (rule 702.181a), also written out by cards
    /// whose text is the same ("create N 1/1 red Warrior creature tokens
    /// that are tapped and attacking. Sacrifice them at the beginning of the
    /// next end step"): create `count` 1/1 red Warrior tokens (computed as
    /// it resolves, 608.2h) tapped (110.5b) and attacking (508.4), then a
    /// delayed triggered ability sacrificing them at the beginning of the
    /// next end step (603.7a), about those tokens only (603.7c).
    pub fn mobilize(count: Amount) -> Effect {
        Effect::seq(vec![
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(
                    registry::token(&WARRIOR).expect("the Warrior token (a compiled token)"),
                ),
                count,
                tapped: true,
                counters: vec![],
                attached_to: None,
            }
            .named("created"),
            // Rule 508.4: they enter attacking; they never "attacked".
            Effect::PutIntoCombatAttacking(Objects::named("created")),
            // Rule 603.7c: "them" are the tokens just created.
            Effect::delayed(
                DelayedAt::NextEndStep,
                Effect::sacrifice(Objects::named("created")),
            ),
        ])
    }
}

impl Ability {
    /// Mobilize N (rule 702.181a): "Whenever this creature attacks, create N
    /// 1/1 red Warrior creature tokens. Those tokens enter tapped and
    /// attacking. Sacrifice them at the beginning of the next end step."
    pub fn mobilize(n: u32) -> Ability {
        let count = match n {
            1 => "1".to_string(),
            n => super::number_word(n as i32),
        };
        Self::triggered(
            Trigger::attacks(ObjectFilter::attached_self()),
            vec![],
            Effect::mobilize(Amount::Fixed(n as i32)),
        )
        .with_text(&format!("Mobilize {n} ({})", reminder(&count)))
    }

    /// "Mobilize X, where X is [amount]" (rule 702.181a): X is computed as
    /// the ability resolves (608.2h). `where_x` is the printed clause after
    /// "where X is" ("the number of creature cards in your graveyard").
    pub fn mobilize_x(x: Amount, where_x: &str) -> Ability {
        Self::triggered(
            Trigger::attacks(ObjectFilter::attached_self()),
            vec![],
            Effect::mobilize(x),
        )
        .with_text(&format!(
            "Mobilize X, where X is {where_x}. ({})",
            reminder("X")
        ))
    }
}
