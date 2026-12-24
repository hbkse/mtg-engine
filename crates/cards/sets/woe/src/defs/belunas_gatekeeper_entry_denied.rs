use crate::ids::BELUNAS_GATEKEEPER_ENTRY_DENIED;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Beluna's Gatekeeper: (no rules text)
// // Entry Denied: Return target creature you don't control with mana value 3 or less to its owner's hand. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BELUNAS_GATEKEEPER_ENTRY_DENIED,
        "Beluna's Gatekeeper",
        "{5}{U}",
        &["Giant", "Soldier"],
        6,
        5,
    )
    .with_adventure(
        CardDefinition::sorcery(BELUNAS_GATEKEEPER_ENTRY_DENIED, "Entry Denied", "{1}{U}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::object(
                    ObjectFilter::creature()
                        .opponent_controls()
                        .max_mana_value(3),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            ),
    )
}
