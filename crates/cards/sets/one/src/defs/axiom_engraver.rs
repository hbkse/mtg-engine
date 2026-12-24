use crate::helpers::*;
use crate::ids::AXIOM_ENGRAVER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Axiom Engraver: This creature enters with two oil counters on it.
// {T}, Remove an oil counter from this creature, Discard a card: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AXIOM_ENGRAVER,
        "Axiom Engraver",
        "{1}{R}",
        &["Phyrexian", "Wizard"],
        1,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: oil(),
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::RemoveCounters {
                    counter: oil(),
                    count: 1,
                },
                Cost::DiscardCard,
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{T}, Remove an oil counter from this creature, Discard a card: Draw a card."),
    )
}
