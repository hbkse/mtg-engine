use crate::helpers::*;
use crate::ids::URZA_POWERSTONE_PRODIGY;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Vigilance, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Urza, Powerstone Prodigy: Vigilance
// {1}, {T}: Draw a card, then discard a card.
// Whenever you discard one or more artifact cards, create a tapped Powerstone token. This ability triggers only once each turn. (The token is an artifact with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        URZA_POWERSTONE_PRODIGY,
        "Urza, Powerstone Prodigy",
        "{2}{U}",
        &["Human", "Artificer"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::activated(vec![mana("{1}"), Cost::Tap], vec![], loot())
            .with_text("{1}, {T}: Draw a card, then discard a card."),
    )
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::OneOrMore(
                EventFilter::discarded(Who::You)
                    .object(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact)),
            ),
            vec![],
            create_powerstones(1),
        )
        .with_text("Whenever you discard one or more artifact cards, create a tapped Powerstone token. This ability triggers only once each turn."),
    )
}
