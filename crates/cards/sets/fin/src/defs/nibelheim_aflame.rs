use crate::ids::NIBELHEIM_AFLAME;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nibelheim Aflame: Choose target creature you control. It deals damage equal to its power to each other creature. If this spell was cast from a graveyard, discard your hand and draw four cards.
// Flashback {5}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NIBELHEIM_AFLAME, "Nibelheim Aflame", "{2}{R}{R}")
        .with_ability(Ability::flashback("{5}{R}{R}"))
        .spell(
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::Target(0),
                    to: DamageTo::Each(ObjectFilter::creature().other_than_target(0)),
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Power,
                    },
                },
                Effect::when(
                    Condition::CastFromGraveyard,
                    Effect::seq(vec![
                        Effect::Discard {
                            player: PlayerRef::Controller,
                            count: None,
                        },
                        Effect::draw(4),
                    ]),
                ),
            ]),
        )
}
