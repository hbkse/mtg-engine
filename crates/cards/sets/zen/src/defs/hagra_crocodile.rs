use crate::helpers::*;
use crate::ids::HAGRA_CROCODILE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Hagra Crocodile: This creature can't block.
// Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAGRA_CROCODILE,
        "Hagra Crocodile",
        "{3}{B}",
        &["Crocodile"],
        3,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        )
        .with_text("Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn."),
    )
}
