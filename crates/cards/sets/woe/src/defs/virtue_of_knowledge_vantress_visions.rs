use crate::ids::VIRTUE_OF_KNOWLEDGE_VANTRESS_VISIONS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Virtue of Knowledge: If a permanent entering causes a triggered ability of a permanent you control to trigger, that ability triggers an additional time.
// // Vantress Visions: Copy target activated or triggered ability you control. You may choose new targets for the copy. (Then exile this card. You may cast the enchantment later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        VIRTUE_OF_KNOWLEDGE_VANTRESS_VISIONS,
        "Virtue of Knowledge",
        "{4}{U}",
    )
    // Rule 603.2d.
    .with_ability(Ability::Static(
        StaticAbility::triggers_additional_time_caused_by(
            ObjectFilter::permanent().you_control(),
            EventFilter::enters(ObjectFilter::permanent()),
        ),
    ))
    .with_adventure(
        CardDefinition::instant(
            VIRTUE_OF_KNOWLEDGE_VANTRESS_VISIONS,
            "Vantress Visions",
            "{1}{U}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![TargetSpec::own_stack_ability(false)],
            Effect::CopyAbility {
                target: Objects::Target(0),
            },
        ),
    )
}
