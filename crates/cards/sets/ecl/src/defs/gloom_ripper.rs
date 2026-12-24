use crate::helpers::*;
use crate::ids::GLOOM_RIPPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Gloom Ripper: When this creature enters, target creature you control gets +X/+0 until end of turn and up to one target creature an opponent controls gets -0/-X until end of turn, where X is the number of Elves you control plus the number of Elf cards in your graveyard.
pub fn card() -> CardDefinition {
    let x = || {
        count(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
            ObjectFilter::permanent().you_control().subtype("Elf"),
            ObjectFilter::card_in_graveyard().you_own().subtype("Elf"),
        ]))
    };
    CardDefinition::creature(
        GLOOM_RIPPER,
        "Gloom Ripper",
        "{3}{B}{B}",
        &["Elf", "Assassin"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![
                TargetSpec::object(creatures_you_control()),
                TargetSpec::object(opponents_creature())
                    .optional()
                    .separate_word(),
            ],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Target(0),
                    power: x(),
                    toughness: Amount::Fixed(0),
                },
                Effect::Pump {
                    what: Objects::Target(1),
                    power: Amount::Fixed(0),
                    toughness: Amount::Scaled(Box::new(x()), -1),
                },
            ]),
        )
        .with_text("When this creature enters, target creature you control gets +X/+0 until end of turn and up to one target creature an opponent controls gets -0/-X until end of turn, where X is the number of Elves you control plus the number of Elf cards in your graveyard."),
    )
}
