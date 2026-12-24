use crate::ids::GARENBRIG_SQUIRE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Garenbrig Squire: Whenever you cast a creature spell that has an Adventure, this creature gets +1/+1 until end of turn. (It doesn't need to have gone on the adventure first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GARENBRIG_SQUIRE,
        "Garenbrig Squire",
        "{1}{G}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .with_adventure(),
            ),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever you cast a creature spell that has an Adventure, this creature gets +1/+1 until end of turn."),
    )
}
