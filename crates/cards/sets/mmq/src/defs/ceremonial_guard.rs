use crate::ids::CEREMONIAL_GUARD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Ceremonial Guard: When this creature attacks or blocks, destroy it at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CEREMONIAL_GUARD,
        "Ceremonial Guard",
        "{2}{R}",
        &["Human", "Soldier"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_attacks(),
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![],
            Effect::delayed(DelayedAt::EndOfCombat, Effect::Destroy(Objects::This)),
        )
        .with_text("When this creature attacks or blocks, destroy it at end of combat."),
    )
}
