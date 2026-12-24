use crate::ids::EMERITUS_OF_CONFLICT_LIGHTNING_BOLT;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Emeritus of Conflict: First strike
// Whenever you cast your third spell each turn, this creature becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Lightning Bolt: Lightning Bolt deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMERITUS_OF_CONFLICT_LIGHTNING_BOLT,
        "Emeritus of Conflict",
        "{1}{R}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 3),
            vec![],
            Effect::BecomePrepared(Objects::This),
        )
        .with_text("Whenever you cast your third spell each turn, this creature becomes prepared."),
    )
    .with_prepare_spell(
        CardDefinition::instant(EMERITUS_OF_CONFLICT_LIGHTNING_BOLT, "Lightning Bolt", "{R}")
            .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0)),
    )
}
