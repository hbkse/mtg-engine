use crate::helpers::{artifact, artifacts_you_control, mana};
use crate::ids::IMSKIR_IRON_EATER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Imskir Iron-Eater: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// When Imskir enters, you draw X cards and you lose X life, where X is half the number of artifacts you control, rounded down.
// {3}{R}, Sacrifice an artifact: Imskir deals damage equal to the sacrificed artifact's mana value to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IMSKIR_IRON_EATER, "Imskir Iron-Eater", "{6}{B}{R}", &["Demon"], 5, 5)
        .legendary()
        .with_ability(Ability::Affinity(artifact()))
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                // X is calculated once (ruling).
                Effect::call_amount(
                    "x",
                    Amount::Half {
                        of: Box::new(artifacts_you_control()),
                        round_up: false,
                    },
                ),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::named("x"),
                },
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::named("x"),
                },
            ]))
            .with_text("When Imskir enters, you draw X cards and you lose X life, where X is half the number of artifacts you control, rounded down."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{3}{R}"),
                    Cost::SacrificeMatching(artifact().you_control()),
                ],
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    // Rule 608.2h: as it last existed on the battlefield.
                    amount: Amount::Quantity {
                        of: Objects::PermanentsPaidForCost,
                        what: Quantity::ManaValue,
                    },
                },
            )
            .with_text("{3}{R}, Sacrifice an artifact: Imskir deals damage equal to the sacrificed artifact's mana value to any target."),
        )
}
