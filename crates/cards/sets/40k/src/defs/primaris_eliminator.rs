use crate::ids::PRIMARIS_ELIMINATOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Primaris Eliminator: When this creature enters, choose one —
// • Executioner Round — Destroy target creature.
// • Hyperfrag Round — Creatures target player controls get -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIMARIS_ELIMINATOR,
        "Primaris Eliminator",
        "{4}{B}",
        &["Astartes", "Warrior"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::creature()],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::player()],
                    Effect::Pump {
                        what: Objects::Matching(ObjectFilter::creature().controlled_by_target(0)),
                        power: Amount::Fixed(-2),
                        toughness: Amount::Fixed(-2),
                    },
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Executioner Round — Destroy target creature.\n• Hyperfrag Round — Creatures target player controls get -2/-2 until end of turn."),
    )
}
