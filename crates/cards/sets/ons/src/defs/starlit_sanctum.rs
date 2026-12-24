use crate::helpers::*;
use crate::ids::STARLIT_SANCTUM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Starlit Sanctum: {T}: Add {C}.
// {W}, {T}, Sacrifice a Cleric creature: You gain life equal to the sacrificed creature's toughness.
// {B}, {T}, Sacrifice a Cleric creature: Target player loses life equal to the sacrificed creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::land(STARLIT_SANCTUM, "Starlit Sanctum")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{W}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(creatures_of_type("Cleric")),
                ],
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::PaidForCost,
                        what: Quantity::Toughness,
                    },
                },
            )
            .with_text("{W}, {T}, Sacrifice a Cleric creature: You gain life equal to the sacrificed creature's toughness."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{B}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(creatures_of_type("Cleric")),
                ],
                vec![TargetSpec::player()],
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::PaidForCost,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("{B}, {T}, Sacrifice a Cleric creature: Target player loses life equal to the sacrificed creature's power."),
        )
}
