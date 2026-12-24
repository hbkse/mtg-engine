use crate::helpers::*;
use crate::ids::DREAD_PRESENCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dread Presence: Whenever a Swamp you control enters, choose one —
// • You draw a card and you lose 1 life.
// • This creature deals 2 damage to any target and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAD_PRESENCE,
        "Dread Presence",
        "{3}{B}",
        &["Nightmare"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::enters(ObjectFilter::permanent().subtype("Swamp").you_control()),
            None,
            vec![
                (
                    vec![],
                    Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
                ),
                (
                    vec![TargetSpec::any_target()],
                    Effect::seq(vec![Effect::damage(2, 0), Effect::gain_life(2)]),
                ),
            ],
            false,
        )
        .with_text("Whenever a Swamp you control enters, choose one —\n• You draw a card and you lose 1 life.\n• This creature deals 2 damage to any target and you gain 2 life."),
    )
}
