use crate::helpers::*;
use crate::ids::VICTUAL_SLIVER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Victual Sliver: All Slivers have "{2}, Sacrifice this permanent: You gain 4 life."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VICTUAL_SLIVER,
        "Victual Sliver",
        "{G}{W}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(slivers_have(
        Ability::activated(
            vec![mana("{2}"), Cost::SacrificeThis],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(4),
            },
        )
        .with_text("{2}, Sacrifice this permanent: You gain 4 life."),
    ))
}
