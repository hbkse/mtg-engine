use crate::helpers::*;
use crate::ids::FORK;
use mtg_engine_core::ability::CopyExceptions;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Fork: Copy target instant or sorcery spell, except that the copy is red. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FORK, "Fork", "{R}{R}").spell(
        vec![TargetSpec::object(instant_or_sorcery_spell())],
        Effect::copy_spell(0).copy_except(CopyExceptions {
            set_colors: Some(vec![Color::Red]),
            ..Default::default()
        }),
    )
}
