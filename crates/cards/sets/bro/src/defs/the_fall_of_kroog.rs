use crate::ids::THE_FALL_OF_KROOG;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Fall of Kroog: Choose target opponent. Destroy target land that player controls. The Fall of Kroog deals 3 damage to that player and 1 damage to each creature they control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THE_FALL_OF_KROOG, "The Fall of Kroog", "{4}{R}{R}").spell(
        vec![
            TargetSpec::opponent(),
            // Rule 601.2c: "that player" is the opponent chosen as target 0.
            TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .controlled_by_target(0),
            ),
        ],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(1)),
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Target(0), Amount::Fixed(3)),
                    (
                        DamageTo::Each(ObjectFilter::creature().controlled_by_target(0)),
                        Amount::Fixed(1),
                    ),
                ],
            ),
        ]),
    )
}
