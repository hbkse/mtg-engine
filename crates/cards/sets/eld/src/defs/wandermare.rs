use crate::helpers::*;
use crate::ids::WANDERMARE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Wandermare: Whenever you cast a creature spell that has an Adventure, put a +1/+1 counter on this creature. (It doesn't need to have gone on the adventure first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WANDERMARE, "Wandermare", "{1}{G}{W}", &["Horse"], 3, 3).with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .with_adventure(),
            ),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("Whenever you cast a creature spell that has an Adventure, put a +1/+1 counter on this creature."),
    )
}
