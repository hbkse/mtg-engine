use crate::ids::DOMINION_ASSAULT_FORCE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dominion Assault Force: Vigilance
// When this creature enters, choose one —
// • Exile target card from a graveyard.
// • Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOMINION_ASSAULT_FORCE,
        "Dominion Assault Force",
        "{3}{G}",
        &["Jem'Hadar", "Warrior"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                    Effect::Exile {
                        what: Objects::Target(0),
                        until_source_leaves: false,
                    },
                ),
                (vec![], Effect::surveil(1)),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Exile target card from a graveyard.\n• Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)"),
    )
}
