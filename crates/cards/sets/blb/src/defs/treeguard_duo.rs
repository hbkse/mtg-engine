use crate::helpers::*;
use crate::ids::TREEGUARD_DUO;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Treeguard Duo: When this creature enters, until end of turn, target creature you control gains vigilance and gets +X/+X, where X is the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TREEGUARD_DUO,
        "Treeguard Duo",
        "{3}{G}",
        &["Frog", "Rabbit"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Vigilance),
                Effect::Pump {
                    what: Objects::Target(0),
                    power: count(creatures_you_control()),
                    toughness: count(creatures_you_control()),
                },
            ]),
        )
        .with_text("When this creature enters, until end of turn, target creature you control gains vigilance and gets +X/+X, where X is the number of creatures you control."),
    )
}
