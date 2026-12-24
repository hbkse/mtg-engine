use crate::helpers::*;
use crate::ids::RIPCHAIN_RAZORKIN;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Ripchain Razorkin: Reach
// {2}{R}, Sacrifice a land: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIPCHAIN_RAZORKIN,
        "Ripchain Razorkin",
        "{3}{R}",
        &["Human", "Berserker"],
        5,
        3,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{R}"),
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}{R}, Sacrifice a land: Draw a card."),
    )
}
