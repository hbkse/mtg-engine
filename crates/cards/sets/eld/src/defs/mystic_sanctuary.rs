use crate::helpers::*;
use crate::ids::MYSTIC_SANCTUARY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::mana::ManaType::Blue;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mystic Sanctuary: ({T}: Add {U}.)
// This land enters tapped unless you control three or more other Islands.
// When this land enters untapped, you may put target instant or sorcery card from your graveyard on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::land(MYSTIC_SANCTUARY, "Mystic Sanctuary")
        .with_subtypes(&["Island"])
        .with_ability(enters_tapped_unless(control_at_least(
            ObjectFilter::permanent().subtype("Island").other(),
            3,
        )))
        .with_ability(Ability::tap_for_mana(Blue))
        .with_ability(
            // Rule 603.2: "enters untapped" is part of the trigger event, not
            // an intervening "if" (603.4): tapping it in response changes nothing.
            Ability::triggered(
                Trigger::enters(ObjectFilter::attached_self().tapped(false)),
                vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
                Effect::Optional {
                    effect: Box::new(Effect::PutIntoLibrary {
                        what: Objects::Target(0),
                        position: LibraryPosition::Top,
                    }),
                },
            )
            .with_text("When this land enters untapped, you may put target instant or sorcery card from your graveyard on top of your library."),
        )
}
