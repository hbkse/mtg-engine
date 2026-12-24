use crate::ids::LUNAR_FORCE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Lunar Force: When an opponent casts a spell, sacrifice this enchantment and counter that spell.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LUNAR_FORCE, "Lunar Force", "{2}{U}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            vec![],
            Effect::seq(vec![
                Effect::sacrifice(Objects::This),
                Effect::counter(Objects::Triggering),
            ]),
        )
        .with_text(
            "When an opponent casts a spell, sacrifice this enchantment and counter that spell.",
        ),
    )
}
