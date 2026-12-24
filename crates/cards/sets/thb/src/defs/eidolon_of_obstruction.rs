use crate::ids::EIDOLON_OF_OBSTRUCTION;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Eidolon of Obstruction: First strike
// Loyalty abilities of planeswalkers your opponents control cost {1} more to activate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EIDOLON_OF_OBSTRUCTION,
        "Eidolon of Obstruction",
        "{1}{W}",
        &["Spirit"],
        2,
        1,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::FirstStrike])
    // Rules 606.3 / 602.2b: only loyalty abilities.
    .with_ability(Ability::Static(
        StaticAbility::activation_cost_increase(
            ObjectFilter::permanent()
                .with_type(CardType::Planeswalker)
                .opponent_controls(),
            "{1}",
        )
        .loyalty_abilities_only(),
    ))
}
