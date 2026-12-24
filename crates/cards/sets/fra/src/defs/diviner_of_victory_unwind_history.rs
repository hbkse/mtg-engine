use crate::ids::DIVINER_OF_VICTORY_UNWIND_HISTORY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Diviner of Victory: This creature enters prepared. Whenever you scry or surveil, this creature gets +1/+1 until end of turn.
// // Unwind History: Return target creature an opponent controls with mana value 3 or less to its owner's hand. Surveil 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIVINER_OF_VICTORY_UNWIND_HISTORY,
        "Diviner of Victory",
        "{U}",
        &["Dwarf", "Wizard"],
        1,
        1,
    )
    .with_ability(Ability::enters_prepared())
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::scries(Who::You), Trigger::surveils(Who::You)]),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever you scry or surveil, this creature gets +1/+1 until end of turn."),
    )
    .with_prepare_spell(
        CardDefinition::sorcery(
            DIVINER_OF_VICTORY_UNWIND_HISTORY,
            "Unwind History",
            "{1}{U}",
        )
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .opponent_controls()
                    .max_mana_value(3),
            )],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::surveil(1),
            ]),
        ),
    )
}
