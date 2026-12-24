use crate::helpers::*;
use crate::ids::DUAL_STRIKE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;

// Dual Strike: When you next cast an instant or sorcery spell with mana value 4 or less this turn, copy that spell. You may choose new targets for the copy.
// Foretell {R}
pub fn card() -> CardDefinition {
    CardDefinition::instant(DUAL_STRIKE, "Dual Strike", "{R}{R}")
        .with_ability(Ability::foretell("{R}"))
        .spell(
            vec![],
            // Rule 603.7a: a delayed triggered ability; 707.10c: the copy
            // may get new targets.
            Effect::Delayed {
                at: DelayedAt::YouNextCast(instant_or_sorcery_spell().max_mana_value(4)),
                effect: Box::new(Effect::copy_spell(Objects::Triggering)),
                targets: vec![],
                this_turn: true,
            },
        )
}
