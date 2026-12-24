use crate::helpers::*;
use crate::ids::DAMAGE_CONTROL_CREW;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Damage Control Crew: When this creature enters, choose one —
// • Repair — Return target card with mana value 4 or greater from your graveyard to your hand.
// • Impound — Exile target artifact or enchantment.
// (Repair and Impound are mode names with no rules meaning.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAMAGE_CONTROL_CREW,
        "Damage Control Crew",
        "{3}{G}",
        &["Human", "Citizen"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .you_control()
                            .min_mana_value(4),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(artifact_or_enchantment())],
                    Effect::exile(Objects::Target(0)),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Repair — Return target card with mana value 4 or greater from your graveyard to your hand.\n• Impound — Exile target artifact or enchantment."),
    )
}
