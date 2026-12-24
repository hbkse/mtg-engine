use crate::helpers::*;
use crate::ids::LURRUS_OF_THE_DREAM_DEN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::mechanics::companion::CompanionCondition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Lurrus of the Dream-Den: Companion — Each permanent card in your starting deck has mana value 2 or less. (If this card is your chosen companion, you may put it into your hand from outside the game for {3} as a sorcery.)
// Lifelink
// Once during each of your turns, you may cast a permanent spell with mana value 2 or less from your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LURRUS_OF_THE_DREAM_DEN,
        "Lurrus of the Dream-Den",
        "{1}{W/B}{W/B}",
        &["Cat", "Nightmare"],
        3,
        2,
    )
    .legendary()
    .with_ability(Ability::companion(CompanionCondition::EachCard {
        cards: permanent_card(FilterZone::Any),
        must: ObjectFilter::in_zone(FilterZone::Any).max_mana_value(2),
    }))
    .with_keywords(&[Keyword::Lifelink])
    // Rule 601.3: once during each of your turns.
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: permanent_card(FilterZone::Graveyard)
            .you_own()
            .max_mana_value(2),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::PermissionUnusedThisTurn,
        ])),
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
}
