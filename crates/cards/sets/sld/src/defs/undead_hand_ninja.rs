use crate::helpers::*;
use crate::ids::UNDEAD_HAND_NINJA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Undead Hand Ninja: Deathtouch
// Whenever one or more creature cards leave your graveyard, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDEAD_HAND_NINJA,
        "Undead Hand Ninja",
        "{1}{B}",
        &["Zombie", "Ninja", "Villain"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                card_leaves_your_graveyard().object(
                    ObjectFilter::in_zone(FilterZone::Any)
                        .you_own()
                        .with_type(CardType::Creature),
                ),
            ),
            vec![],
            drain(1),
        )
        .with_text("Whenever one or more creature cards leave your graveyard, each opponent loses 1 life and you gain 1 life."),
    )
}
