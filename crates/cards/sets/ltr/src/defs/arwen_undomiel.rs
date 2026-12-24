use crate::helpers::*;
use crate::ids::ARWEN_UNDOMIEL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Arwen Undómiel: Whenever you scry, put a +1/+1 counter on target creature.
// {4}{G}{U}: Scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARWEN_UNDOMIEL,
        "Arwen Undómiel",
        "{G}{U}",
        &["Elf", "Noble"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::scries(Who::You),
            vec![TargetSpec::creature()],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("Whenever you scry, put a +1/+1 counter on target creature."),
    )
    .with_ability(
        Ability::activated(vec![mana("{4}{G}{U}")], vec![], Effect::scry(2))
            .with_text("{4}{G}{U}: Scry 2."),
    )
}
