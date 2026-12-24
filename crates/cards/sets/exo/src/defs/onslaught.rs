use crate::ids::ONSLAUGHT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Onslaught: Whenever you cast a creature spell, tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ONSLAUGHT, "Onslaught", "{R}").with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().with_type(CardType::Creature),
            ),
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Whenever you cast a creature spell, tap target creature."),
    )
}
