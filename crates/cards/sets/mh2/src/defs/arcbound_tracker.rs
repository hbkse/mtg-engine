use crate::helpers::*;
use crate::ids::ARCBOUND_TRACKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Arcbound Tracker: Menace
// Modular 2 (This creature enters with two +1/+1 counters on it. When it dies, you may put its +1/+1 counters on target artifact creature.)
// Whenever you cast a spell other than your first spell each turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARCBOUND_TRACKER, "Arcbound Tracker", "{2}{R}", &["Dog"], 0, 0)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Menace])
        .modular(2)
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::You,
                    ObjectFilter::spell().nth_or_later_spell_this_turn(2),
                ),
                vec![],
                plus_one_counter_on(Objects::This),
            )
            .with_text("Whenever you cast a spell other than your first spell each turn, put a +1/+1 counter on this creature."),
        )
}
