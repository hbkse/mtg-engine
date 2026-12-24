use crate::helpers::*;
use crate::ids::WITCHS_COTTAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::mana::ManaType::Black;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Witch's Cottage: ({T}: Add {B}.)
// This land enters tapped unless you control three or more other Swamps.
// When this land enters untapped, you may put target creature card from your graveyard on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::land(WITCHS_COTTAGE, "Witch's Cottage")
        .with_subtypes(&["Swamp"])
        .with_ability(enters_tapped_unless(control_at_least(
            ObjectFilter::permanent().subtype("Swamp").other(),
            3,
        )))
        .with_ability(Ability::tap_for_mana(Black))
        .with_ability(
            // Rule 603.2: "enters untapped" is part of the trigger event, not
            // an intervening "if" (603.4): tapping it in response changes nothing.
            Ability::triggered(
                Trigger::enters(ObjectFilter::attached_self().tapped(false)),
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::Optional {
                    effect: Box::new(Effect::PutIntoLibrary {
                        what: Objects::Target(0),
                        position: LibraryPosition::Top,
                    }),
                },
            )
            .with_text("When this land enters untapped, you may put target creature card from your graveyard on top of your library."),
        )
}
