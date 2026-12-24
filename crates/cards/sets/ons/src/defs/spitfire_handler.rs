use crate::helpers::*;
use crate::ids::SPITFIRE_HANDLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Spitfire Handler: This creature can't block creatures with power greater than this creature's power.
// {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPITFIRE_HANDLER,
        "Spitfire Handler",
        "{1}{R}",
        &["Goblin"],
        1,
        1,
    )
    .with_ability(restricted(
        ObjectFilter::attached_self(),
        Restriction::CantBlockCreatures(ObjectFilter::creature().min_power_amount(Amount::Plus(
            Box::new(Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            }),
            1,
        ))),
    ))
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
}
