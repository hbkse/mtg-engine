use crate::helpers::*;
use crate::ids::BLIGHTED_STEPPE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::ManaType::Colorless;

// Blighted Steppe: {T}: Add {C}.
// {3}{W}, {T}, Sacrifice this land: You gain 2 life for each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::land(BLIGHTED_STEPPE, "Blighted Steppe")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{3}{W}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Scaled(Box::new(count(creatures_you_control())), 2),
                },
            )
            .with_text(
                "{3}{W}, {T}, Sacrifice this land: You gain 2 life for each creature you control.",
            ),
        )
}
