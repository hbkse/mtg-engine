use crate::helpers::*;
use crate::ids::SANCTIFIER_EN_VEC;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sanctifier en-Vec: Protection from black and from red
// When this creature enters, exile all cards that are black or red from all graveyards.
// If a black or red permanent, spell, or card not on the battlefield would be put into a graveyard, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANCTIFIER_EN_VEC,
        "Sanctifier en-Vec",
        "{W}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(protection_from(Color::Black))
    .with_ability(protection_from(Color::Red))
    .with_ability(
        Ability::when_enters(Effect::exile(Objects::Matching(
            ObjectFilter::card_in_graveyard()
                .color(Color::Black)
                .color(Color::Red),
        )))
        .with_text(
            "When this creature enters, exile all cards that are black or red from all graveyards.",
        ),
    )
    // Ruling: the color it has in the zone it leaves, not in the graveyard.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::in_zone(FilterZone::Any)
                .color(Color::Black)
                .color(Color::Red),
        },
        instead: Instead::Exile,
    }))
}
