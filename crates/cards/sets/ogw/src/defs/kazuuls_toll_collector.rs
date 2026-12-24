use crate::helpers::*;
use crate::ids::KAZUULS_TOLL_COLLECTOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kazuul's Toll Collector: {0}: Attach target Equipment you control to this creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAZUULS_TOLL_COLLECTOR,
        "Kazuul's Toll Collector",
        "{2}{R}",
        &["Ogre", "Warrior"],
        3,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{0}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Equipment").you_control(),
            )],
            Effect::Attach {
                what: Objects::Target(0),
                to: Objects::This,
            },
        )
        .activate_only_as_sorcery()
        .with_text("{0}: Attach target Equipment you control to this creature. Activate only as a sorcery."),
    )
}
