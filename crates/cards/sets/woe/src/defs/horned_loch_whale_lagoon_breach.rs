use crate::helpers::*;
use crate::ids::HORNED_LOCH_WHALE_LAGOON_BREACH;
use mtg_engine_core::ability::{Ability, Keyword::Flash};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Horned Loch-Whale: Flash
// Ward {2}
// This creature enters tapped unless it's your turn.
// // Lagoon Breach: The owner of target attacking creature you don't control puts it on their choice of the top or bottom of their library. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HORNED_LOCH_WHALE_LAGOON_BREACH,
        "Horned Loch-Whale",
        "{4}{U}{U}",
        &["Whale"],
        6,
        6,
    )
    .with_keywords(&[Flash])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(enters_tapped_unless(Condition::YourTurn))
    .with_adventure(
        CardDefinition::instant(HORNED_LOCH_WHALE_LAGOON_BREACH, "Lagoon Breach", "{1}{U}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::object(
                    ObjectFilter::creature().attacking().opponent_controls(),
                )],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::OwnerChooses,
                },
            ),
    )
}
