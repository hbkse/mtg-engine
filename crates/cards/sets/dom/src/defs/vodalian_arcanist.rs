use crate::helpers::*;
use crate::ids::VODALIAN_ARCANIST;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::mana::ManaType::*;

// Vodalian Arcanist: {T}: Add {C}. Spend this mana only to cast an instant or sorcery spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VODALIAN_ARCANIST,
        "Vodalian Arcanist",
        "{1}{U}",
        &["Merfolk", "Wizard"],
        1,
        3,
    )
    .with_ability(instant_or_sorcery_mana(
        vec![Cost::Tap],
        ManaProduce::Fixed(vec![Colorless]),
    ))
}
