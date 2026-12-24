use crate::helpers::{discard_for, plus_one_counter};
use crate::ids::MEMORY_WORM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Memory Worm: Paradox — Whenever you cast a spell from anywhere other than your hand, this creature deals 2 damage to target player. That player discards a card, then draws a card. Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MEMORY_WORM, "Memory Worm", "{1}{R}", &["Alien", "Worm"], 1, 1).with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().not_cast_from_hand()),
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::damage(2, 0),
                discard_for(1, PlayerRef::Target(0)),
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                },
                plus_one_counter(Objects::This),
            ]),
        )
        .with_text("Paradox — Whenever you cast a spell from anywhere other than your hand, this creature deals 2 damage to target player. That player discards a card, then draws a card. Put a +1/+1 counter on this creature."),
    )
}
