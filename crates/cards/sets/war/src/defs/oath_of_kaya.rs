use crate::ids::OATH_OF_KAYA;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Oath of Kaya: When Oath of Kaya enters, it deals 3 damage to any target and you gain 3 life.
// Whenever an opponent attacks a planeswalker you control with one or more creatures, Oath of Kaya deals 2 damage to that player and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OATH_OF_KAYA, "Oath of Kaya", "{1}{W}{B}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::any_target()],
                Effect::seq(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Fixed(3),
                    },
                    Effect::gain_life(3),
                ]),
            )
            .with_text("When Oath of Kaya enters, it deals 3 damage to any target and you gain 3 life."),
        )
        .with_ability(
            Ability::triggered(
                // Rule 508.1b.
                Trigger::On(EventFilter::attacked(Who::Opponent).with(
                    EventPredicate::AttackedObject(
                        ObjectFilter::permanent()
                            .with_type(CardType::Planeswalker)
                            .you_control(),
                    ),
                )),
                vec![],
                // Two players: the attacking opponent is each opponent.
                Effect::seq(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::EachOpponent),
                        amount: Amount::Fixed(2),
                    },
                    Effect::gain_life(2),
                ]),
            )
            .with_text("Whenever an opponent attacks a planeswalker you control with one or more creatures, Oath of Kaya deals 2 damage to that player and you gain 2 life."),
        )
}
