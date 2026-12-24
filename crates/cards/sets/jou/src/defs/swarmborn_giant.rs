use crate::ids::SWARMBORN_GIANT;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Swarmborn Giant: When you're dealt combat damage, sacrifice this creature.
// {4}{G}{G}: Monstrosity 2. (If this creature isn't monstrous, put two +1/+1 counters on it and it becomes monstrous.)
// As long as this creature is monstrous, it has reach.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SWARMBORN_GIANT,
        "Swarmborn Giant",
        "{2}{G}{G}",
        &["Giant"],
        6,
        6,
    )
    .with_ability(
        Ability::triggered(
            Trigger::player_dealt_damage(Who::You, Some(true)),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When you're dealt combat damage, sacrifice this creature."),
    )
    .with_ability(Ability::monstrosity(2, "{4}{G}{G}"))
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().monstrous(true),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Reach)),
        },
    ))
}
