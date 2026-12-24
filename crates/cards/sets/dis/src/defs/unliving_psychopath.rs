use crate::helpers::*;
use crate::ids::UNLIVING_PSYCHOPATH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Unliving Psychopath: {B}: This creature gets +1/-1 until end of turn.
// {B}, {T}: Destroy target creature with power less than this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNLIVING_PSYCHOPATH,
        "Unliving Psychopath",
        "{2}{B}{B}",
        &["Zombie", "Assassin"],
        0,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(-1),
            },
        )
        .with_text("{B}: This creature gets +1/-1 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().max_power_amount(Amount::Plus(
                    Box::new(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    }),
                    -1,
                )),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{B}, {T}: Destroy target creature with power less than this creature's power."),
    )
}
