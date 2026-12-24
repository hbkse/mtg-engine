use crate::helpers::*;
use crate::ids::SEA_SCRYER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Sea Scryer: {T}: Add {C}.
// {1}, {T}: Add {U}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEA_SCRYER,
        "Sea Scryer",
        "{1}{U}",
        &["Merfolk", "Wizard"],
        1,
        1,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
    .with_ability(mana_ability(
        vec![mana("{1}"), Cost::Tap],
        Effect::add_mana(ManaType::Blue),
    ))
}
