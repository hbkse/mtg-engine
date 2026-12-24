use crate::helpers::*;
use crate::ids::HYDRO_CHANNELER;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::mana::ManaType::*;

// Hydro-Channeler: {T}: Add {U}. Spend this mana only to cast an instant or sorcery spell.
// {1}, {T}: Add one mana of any color. Spend this mana only to cast an instant or sorcery spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HYDRO_CHANNELER,
        "Hydro-Channeler",
        "{1}{U}",
        &["Merfolk", "Wizard"],
        1,
        3,
    )
    .with_ability(instant_or_sorcery_mana(
        vec![Cost::Tap],
        ManaProduce::Fixed(vec![Blue]),
    ))
    .with_ability(instant_or_sorcery_mana(
        vec![mana("{1}"), Cost::Tap],
        ManaProduce::Choice {
            options: ANY_COLOR.to_vec(),
            count: 1,
        },
    ))
}
