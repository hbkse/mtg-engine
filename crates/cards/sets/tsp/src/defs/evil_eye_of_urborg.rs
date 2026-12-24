use crate::helpers::*;
use crate::ids::EVIL_EYE_OF_URBORG;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Evil Eye of Urborg: Non-Eye creatures you control can't attack.
// Whenever this creature becomes blocked by a creature, destroy that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EVIL_EYE_OF_URBORG,
        "Evil Eye of Urborg",
        "{4}{B}",
        &["Eye"],
        6,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: creatures_you_control().not_subtype("Eye"),
        restriction: Restriction::CantAttack,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                by: None,
            },
            vec![],
            Effect::Destroy(Objects::Triggering),
        )
        .with_text("Whenever this creature becomes blocked by a creature, destroy that creature."),
    )
}
