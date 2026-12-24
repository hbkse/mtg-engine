use crate::helpers::*;
use crate::ids::RAGNAR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ragnar: {G}{W}{U}, {T}: Regenerate target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAGNAR, "Ragnar", "{G}{W}{U}", &["Human", "Cleric"], 2, 2)
        .legendary()
        .with_ability(
            Ability::activated(
                vec![mana("{G}{W}{U}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::regenerate(Objects::Target(0)),
            )
            .with_text("{G}{W}{U}, {T}: Regenerate target creature."),
        )
}
