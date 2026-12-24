use crate::ids::STORM_KINGS_THUNDER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Storm King's Thunder: When you next cast an instant or sorcery spell this turn, copy that spell X times. You may choose new targets for the copies.
// Rule 107.3n: the delayed trigger's X is this spell's X.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STORM_KINGS_THUNDER, "Storm King's Thunder", "{X}{R}{R}{R}").spell(
        vec![],
        Effect::Delayed {
            at: DelayedAt::YouNextCast(
                ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
            ),
            effect: Box::new(Effect::copy_spell(Objects::Triggering).times(Amount::X)),
            targets: vec![],
            this_turn: false,
        },
    )
}
