use crate::ids::MORIA_SCAVENGER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Moria Scavenger: Deathtouch, haste
// {T}, Discard a card: Draw a card. If the discarded card was a creature card, amass Orcs 1. (Put a +1/+1 counter on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MORIA_SCAVENGER,
        "Moria Scavenger",
        "{1}{B}{R}",
        &["Orc", "Rogue"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Deathtouch, Keyword::Haste])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::DiscardCard],
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                // Rule 400.7j: the discarded card, wherever it went.
                Effect::when(
                    Condition::Matches {
                        what: Objects::PaidForCost,
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Creature),
                    },
                    Effect::amass_you("Orc", 1),
                ),
            ]),
        )
        .with_text("{T}, Discard a card: Draw a card. If the discarded card was a creature card, amass Orcs 1."),
    )
}
