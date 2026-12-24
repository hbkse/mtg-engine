use crate::ids::HESITATION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Hesitation: When a player casts a spell, sacrifice this enchantment and counter that spell.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HESITATION, "Hesitation", "{1}{U}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell()),
            vec![],
            Effect::seq(vec![
                Effect::sacrifice(Objects::This),
                Effect::counter(Objects::Triggering),
            ]),
        )
        .with_text(
            "When a player casts a spell, sacrifice this enchantment and counter that spell.",
        ),
    )
}
