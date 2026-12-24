use crate::helpers::*;
use crate::ids::HAZEZON_SHAPER_OF_SAND;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Hazezon, Shaper of Sand: Desertwalk (This creature can't be blocked as long as defending player controls a Desert.)
// You may play Desert lands from your graveyard.
// Whenever a Desert you control enters, create two 1/1 red, green, and white Sand Warrior creature tokens.
pub fn card() -> CardDefinition {
    let deserts = || ObjectFilter::permanent().subtype("Desert");
    CardDefinition::creature(
        HAZEZON_SHAPER_OF_SAND,
        "Hazezon, Shaper of Sand",
        "{R}{G}{W}",
        &["Human", "Warrior"],
        3,
        3,
    )
    .legendary()
    // Rule 702.14a.
    .with_ability(Ability::landwalk(deserts().with_type(CardType::Land)))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_graveyard()
            .you_control()
            .with_type(CardType::Land)
            .subtype("Desert"),
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::enters(deserts().you_control()),
            vec![],
            Effect::create_tokens(token("dmu", token_ids::SAND_WARRIOR), 2),
        )
        .with_text("Whenever a Desert you control enters, create two 1/1 red, green, and white Sand Warrior creature tokens."),
    )
}
