use crate::helpers::*;
use crate::ids::ERTAI_WIZARD_ADEPT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Ertai, Wizard Adept: {2}{U}{U}, {T}: Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ERTAI_WIZARD_ADEPT,
        "Ertai, Wizard Adept",
        "{2}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}{U}"), Cost::Tap],
            vec![TargetSpec::spell()],
            Effect::counter(0),
        )
        .with_text("{2}{U}{U}, {T}: Counter target spell."),
    )
}
