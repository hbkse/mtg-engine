use crate::helpers::*;
use crate::ids::ARCADES_THE_STRATEGIST;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Arcades, the Strategist: Flying, vigilance
// Whenever a creature you control with defender enters, draw a card.
// Each creature you control with defender assigns combat damage equal to its toughness rather than its power and can attack as though it didn't have defender.
pub fn card() -> CardDefinition {
    let defenders = || creatures_you_control().with_keyword(Keyword::Defender);
    CardDefinition::creature(
        ARCADES_THE_STRATEGIST,
        "Arcades, the Strategist",
        "{1}{G}{W}{U}",
        &["Elder", "Dragon"],
        3,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(Trigger::enters(defenders()), vec![], Effect::draw(1))
            .with_text("Whenever a creature you control with defender enters, draw a card."),
    )
    .with_ability(Ability::Static(
        StaticAbility::AssignCombatDamageByToughness {
            filter: defenders(),
        },
    ))
    .with_ability(Ability::Static(StaticAbility::AttackAsThoughNoDefender {
        filter: defenders(),
    }))
}
