use crate::ids::RIGHTEOUS_INDIGNATION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Whenever a creature blocks a black or red creature, the blocking creature
// gets +1/+1 until end of turn.
//
// Rule 509.3b: once for each black or red creature it blocks.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RIGHTEOUS_INDIGNATION, "Righteous Indignation", "{2}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::Blocks {
                    what: ObjectFilter::creature(),
                    each_creature: true,
                    blocked: Some(
                        ObjectFilter::creature()
                            .color(Color::Black)
                            .color(Color::Red),
                    ),
                },
                vec![],
                // The blocked creature is the first object, the blocker the second.
                Effect::pump(Objects::TriggeringOther, 1, 1),
            )
            .with_text("Whenever a creature blocks a black or red creature, the blocking creature gets +1/+1 until end of turn."),
        )
}
