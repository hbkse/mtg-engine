use crate::helpers::*;
use crate::ids::MISHRA_EXCAVATION_PRODIGY;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Mishra, Excavation Prodigy: Haste
// {1}, {T}, Discard a card: Draw a card.
// Whenever you discard one or more artifact cards, add {R}{R}. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISHRA_EXCAVATION_PRODIGY,
        "Mishra, Excavation Prodigy",
        "{2}{R}",
        &["Human", "Artificer"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Haste])
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap, Cost::DiscardCard],
            vec![],
            Effect::draw(1),
        )
        .with_text("{1}, {T}, Discard a card: Draw a card."),
    )
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::OneOrMore(
                EventFilter::discarded(Who::You)
                    .object(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact)),
            ),
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Red, ManaType::Red])),
        )
        .with_text("Whenever you discard one or more artifact cards, add {R}{R}. This ability triggers only once each turn."),
    )
}
