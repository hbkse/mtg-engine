use crate::helpers::*;
use crate::ids::APPRENTICE_WIZARD;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Colorless;

// Apprentice Wizard: {U}, {T}: Add {C}{C}{C}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        APPRENTICE_WIZARD,
        "Apprentice Wizard",
        "{1}{U}{U}",
        &["Human", "Wizard"],
        0,
        1,
    )
    .with_ability(mana_ability(
        vec![Cost::Mana(cost("{U}")), Cost::Tap],
        Effect::produce(ManaProduce::Fixed(vec![Colorless, Colorless, Colorless])),
    ))
}
