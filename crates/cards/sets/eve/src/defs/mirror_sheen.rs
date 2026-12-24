use crate::helpers::*;
use crate::ids::MIRROR_SHEEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, TargetSpec};

// Mirror Sheen: {1}{U/R}{U/R}: Copy target instant or sorcery spell that targets you. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MIRROR_SHEEN, "Mirror Sheen", "{1}{U/R}{U/R}").with_ability(
        Ability::activated(
            vec![mana("{1}{U/R}{U/R}")],
            vec![TargetSpec::object(
                instant_or_sorcery_spell().targeting_player(ControllerFilter::You),
            )],
            // Rule 707.10c: the copy's controller may choose new targets.
            Effect::copy_spell(0),
        )
        .with_text("{1}{U/R}{U/R}: Copy target instant or sorcery spell that targets you. You may choose new targets for the copy."),
    )
}
