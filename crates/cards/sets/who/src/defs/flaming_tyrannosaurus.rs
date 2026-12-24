use crate::helpers::plus_one_counter;
use crate::ids::FLAMING_TYRANNOSAURUS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flaming Tyrannosaurus: Menace
// Paradox — Whenever you cast a spell from anywhere other than your hand, this creature deals 3 damage to any target. Then put a +1/+1 counter on this creature.
// When this creature dies, it deals damage equal to its power to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLAMING_TYRANNOSAURUS, "Flaming Tyrannosaurus", "{5}{R}{R}", &["Dinosaur"], 5, 5)
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().not_cast_from_hand()),
                vec![TargetSpec::any_target()],
                Effect::seq(vec![
                    Effect::damage(3, 0),
                    plus_one_counter(Objects::This),
                ]),
            )
            .with_text("Paradox — Whenever you cast a spell from anywhere other than your hand, this creature deals 3 damage to any target. Then put a +1/+1 counter on this creature."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachOpponent),
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("When this creature dies, it deals damage equal to its power to each opponent."),
        )
}
