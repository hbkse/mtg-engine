use crate::helpers::*;
use crate::ids::SCALDKIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Scaldkin: Flying
// {2}{R}, Sacrifice this creature: It deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCALDKIN, "Scaldkin", "{3}{U}", &["Elemental"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{2}{R}"), Cost::SacrificeThis],
                vec![TargetSpec::any_target()],
                Effect::damage(2, 0),
            )
            .with_text("{2}{R}, Sacrifice this creature: It deals 2 damage to any target."),
        )
}
