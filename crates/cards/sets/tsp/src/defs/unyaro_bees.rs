use crate::helpers::*;
use crate::ids::UNYARO_BEES;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Unyaro Bees: Flying
// {G}: This creature gets +1/+1 until end of turn.
// {3}{G}, Sacrifice this creature: It deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(UNYARO_BEES, "Unyaro Bees", "{G}{G}{G}", &["Insect"], 0, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(cost("{G}"))],
                vec![],
                Effect::pump_self(1, 1),
            )
            .with_text("{G}: This creature gets +1/+1 until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(cost("{3}{G}")), Cost::SacrificeThis],
                vec![TargetSpec::any_target()],
                Effect::damage(2, 0),
            )
            .with_text("{3}{G}, Sacrifice this creature: It deals 2 damage to any target."),
        )
}
