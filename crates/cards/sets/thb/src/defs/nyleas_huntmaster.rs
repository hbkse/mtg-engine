use crate::ids::NYLEAS_HUNTMASTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Nylea's Huntmaster: When this creature enters, target creature you control gets +X/+0 until end of turn, where X is your devotion to green.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NYLEAS_HUNTMASTER,
        "Nylea's Huntmaster",
        "{3}{G}",
        &["Centaur", "Shaman"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control()],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Devotion(vec![Color::Green]),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("When this creature enters, target creature you control gets +X/+0 until end of turn, where X is your devotion to green."),
    )
}
