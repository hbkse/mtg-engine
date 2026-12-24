use crate::ids::GRAVE_PERIL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Grave Peril: When a nonblack creature enters, sacrifice this enchantment. If you do, destroy that creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GRAVE_PERIL, "Grave Peril", "{1}{B}").with_ability(
        // The sacrifice is mandatory; the destruction follows only if it
        // happened.
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().not_color(Color::Black)),
            vec![],
            Effect::seq(vec![
                Effect::sacrifice(Objects::This),
                Effect::when(
                    Condition::YouSacrificedThisWay,
                    Effect::Destroy(Objects::Triggering),
                ),
            ]),
        )
        .with_text("When a nonblack creature enters, sacrifice this enchantment. If you do, destroy that creature."),
    )
}
