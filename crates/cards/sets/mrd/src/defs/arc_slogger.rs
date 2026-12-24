use crate::helpers::*;
use crate::ids::ARC_SLOGGER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Arc-Slogger: {R}, Exile the top ten cards of your library: This creature deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARC_SLOGGER, "Arc-Slogger", "{3}{R}{R}", &["Beast"], 4, 5).with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::ExileTopOfLibrary(10)],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("{R}, Exile the top ten cards of your library: This creature deals 2 damage to any target."),
    )
}
