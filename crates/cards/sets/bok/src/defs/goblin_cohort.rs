use crate::ids::GOBLIN_COHORT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Goblin Cohort: This creature can't attack unless you've cast a creature spell this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_COHORT,
        "Goblin Cohort",
        "{R}",
        &["Goblin", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(Condition::happened_this_turn(EventFilter::cast(
            Who::You,
            ObjectFilter::spell().with_type(CardType::Creature),
        )))),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttack,
        },
    ))
}
