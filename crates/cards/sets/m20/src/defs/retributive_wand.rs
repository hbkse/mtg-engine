use crate::helpers::*;
use crate::ids::RETRIBUTIVE_WAND;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Retributive Wand: {3}, {T}: This artifact deals 1 damage to any target.
// When this artifact is put into a graveyard from the battlefield, it deals 5 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RETRIBUTIVE_WAND, "Retributive Wand", "{3}")
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("{3}, {T}: This artifact deals 1 damage to any target."),
        )
        .with_ability(
            // The wand deals the damage from the graveyard (as it last
            // existed on the battlefield, rule 603.10a).
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::attached_self(),
                    FilterZone::Battlefield,
                ),
                vec![TargetSpec::any_target()],
                Effect::damage(5, 0),
            )
            .with_text("When this artifact is put into a graveyard from the battlefield, it deals 5 damage to any target."),
        )
}
