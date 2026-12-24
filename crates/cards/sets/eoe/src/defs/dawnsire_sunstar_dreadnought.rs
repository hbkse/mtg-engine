use crate::helpers::*;
use crate::ids::DAWNSIRE_SUNSTAR_DREADNOUGHT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Dawnsire, Sunstar Dreadnought: Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 20+.)
// 10+ | Whenever you attack, Dawnsire deals 100 damage to up to one target creature or planeswalker.
// 20+ | Flying
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        DAWNSIRE_SUNSTAR_DREADNOUGHT,
        "Dawnsire, Sunstar Dreadnought",
        "{5}",
    )
    .legendary()
    .with_subtypes(&["Spacecraft"])
    .with_pt(20, 20)
    .with_ability(Ability::station())
    .station_symbol(
        10,
        vec![Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![TargetSpec::object(creature_or_planeswalker()).optional()],
            Effect::damage(100, 0),
        )
        .with_text("Whenever you attack, Dawnsire deals 100 damage to up to one target creature or planeswalker.")],
        false,
    )
    .station_symbol(20, vec![Ability::Keyword(Keyword::Flying)], true)
}
