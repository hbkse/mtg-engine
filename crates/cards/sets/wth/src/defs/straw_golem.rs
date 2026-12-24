use crate::ids::STRAW_GOLEM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Straw Golem: When an opponent casts a creature spell, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STRAW_GOLEM, "Straw Golem", "{1}", &["Golem"], 2, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::Opponent,
                    ObjectFilter::spell().with_type(CardType::Creature),
                ),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text("When an opponent casts a creature spell, sacrifice this creature."),
        )
}
