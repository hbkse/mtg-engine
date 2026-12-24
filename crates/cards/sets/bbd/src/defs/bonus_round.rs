use crate::helpers::instant_or_sorcery_spell;
use crate::ids::BONUS_ROUND;
use mtg_engine_core::ability::{Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;

// Bonus Round: Until end of turn, whenever a player casts an instant or sorcery spell, that player copies it and may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BONUS_ROUND, "Bonus Round", "{1}{R}{R}").spell(
        vec![],
        // Rule 707.10: the player who cast the spell controls the copy.
        Effect::delayed_targeting(
            DelayedAt::WheneverThisTurn(Box::new(Trigger::casts(
                Who::Any,
                instant_or_sorcery_spell(),
            ))),
            vec![],
            Effect::CopySpellBy {
                spell: Objects::Triggering,
                copier: PlayerRef::Triggering,
            },
        ),
    )
}
