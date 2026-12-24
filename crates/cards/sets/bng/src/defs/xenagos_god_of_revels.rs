use crate::helpers::*;
use crate::ids::XENAGOS_GOD_OF_REVELS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Xenagos, God of Revels: Indestructible
// As long as your devotion to red and green is less than seven, Xenagos isn't a creature.
// At the beginning of combat on your turn, another target creature you control gains haste and gets +X/+X until end of turn, where X is that creature's power.
pub fn card() -> CardDefinition {
    let x = || Amount::Quantity {
        of: Objects::Target(0),
        what: Quantity::Power,
    };
    CardDefinition::creature(
        XENAGOS_GOD_OF_REVELS,
        "Xenagos, God of Revels",
        "{3}{R}{G}",
        &["God"],
        6,
        5,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(god(vec![Color::Red, Color::Green], 7))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                Effect::Pump {
                    what: Objects::Target(0),
                    power: x(),
                    toughness: x(),
                },
            ]),
        )
        .with_text("At the beginning of combat on your turn, another target creature you control gains haste and gets +X/+X until end of turn, where X is that creature's power."),
    )
}
