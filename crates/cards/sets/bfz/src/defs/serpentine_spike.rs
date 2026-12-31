use crate::ids::SERPENTINE_SPIKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Serpentine Spike: Devoid (This card has no color.)
// Serpentine Spike deals 2 damage to target creature, 3 damage to another target creature, and 4 damage to a third target creature. If a creature dealt damage this way would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SERPENTINE_SPIKE, "Serpentine Spike", "{5}{R}{R}")
        .devoid()
        .spell(
            vec![
                TargetSpec::creature(),
                TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
                TargetSpec::object(
                    ObjectFilter::creature()
                        .other_than_target(0)
                        .other_than_target(1),
                ),
            ],
            Effect::seq(vec![
                Effect::damage_at_once(
                    Objects::This,
                    vec![
                        (DamageTo::Target(0), Amount::Fixed(2)),
                        (DamageTo::Target(1), Amount::Fixed(3)),
                        (DamageTo::Target(2), Amount::Fixed(4)),
                    ],
                )
                .named("damaged"),
                Effect::exile_instead_of_dying(Objects::Matching(
                    ObjectFilter::creature().among(Objects::named("damaged")),
                )),
            ]),
        )
}
