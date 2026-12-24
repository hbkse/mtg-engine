use crate::helpers::*;
use crate::ids::VEXING_SHUSHER;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Vexing Shusher: This spell can't be countered.
// {R/G}: Target spell can't be countered.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VEXING_SHUSHER,
        "Vexing Shusher",
        "{R/G}{R/G}",
        &["Goblin", "Shaman"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_ability(
        Ability::activated(
            vec![mana("{R/G}")],
            vec![TargetSpec::spell()],
            // Rule 101.2: the spell gains the quality for as long as it is
            // on the stack this turn.
            Effect::gain_ability(
                Objects::Target(0),
                Ability::Static(StaticAbility::cant_be_countered(
                    ObjectFilter::spell().this(),
                )),
            ),
        )
        .with_text("{R/G}: Target spell can't be countered."),
    )
}
