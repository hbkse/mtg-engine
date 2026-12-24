use crate::helpers::*;
use crate::ids::DIRE_TACTICS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dire Tactics: Exile target creature. If you don't control a Human, you lose life equal to that creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DIRE_TACTICS, "Dire Tactics", "{W}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            // Rule 608.2h: its toughness as it last existed.
            Effect::when(
                Condition::Not(Box::new(you_control_one(
                    ObjectFilter::permanent().you_control().subtype("Human"),
                ))),
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Toughness,
                    },
                },
            ),
        ]),
    )
}
