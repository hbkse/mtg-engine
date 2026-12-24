use crate::helpers::*;
use crate::ids::TWINFERNO;
use mtg_engine_core::ability::Keyword::DoubleStrike;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Twinferno: Choose one —
// • When you cast your next instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy.
// • Target creature you control gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TWINFERNO, "Twinferno", "{1}{R}").modal(vec![
        (
            vec![],
            // Rule 603.7a: a delayed triggered ability; 707.10c: the copy
            // may get new targets.
            Effect::Delayed {
                at: DelayedAt::YouNextCast(instant_or_sorcery_spell()),
                effect: Box::new(Effect::copy_spell(Objects::Triggering)),
                targets: vec![],
                this_turn: true,
            },
        ),
        (
            vec![TargetSpec::creature().you_control()],
            Effect::gain_keyword(Objects::Target(0), DoubleStrike),
        ),
    ])
}
