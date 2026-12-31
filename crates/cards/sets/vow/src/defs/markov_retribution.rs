use crate::helpers::*;
use crate::ids::MARKOV_RETRIBUTION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Markov Retribution: Choose one or both —
// • Creatures you control get +1/+0 until end of turn.
// • Target Vampire you control deals damage equal to its power to another target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MARKOV_RETRIBUTION, "Markov Retribution", "{2}{R}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![],
                    Effect::Pump {
                        what: Objects::Matching(creatures_you_control()),
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(0),
                    },
                ),
                (
                    vec![
                        TargetSpec::object(
                            ObjectFilter::permanent().you_control().subtype("Vampire"),
                        ),
                        TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
                    ],
                    Effect::DealDamage {
                        from: Objects::Target(0),
                        to: DamageTo::Target(1),
                        amount: Amount::Quantity {
                            of: Objects::Target(0),
                            what: Quantity::Power,
                        },
                    },
                ),
            ],
        )
        .choosing_at_least(1)
}
