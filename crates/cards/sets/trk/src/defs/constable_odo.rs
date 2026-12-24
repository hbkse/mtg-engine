use crate::helpers::*;
use crate::ids::CONSTABLE_ODO;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Constable Odo: When Constable Odo enters, choose one —
// • Tap target creature an opponent controls. Put two stun counters on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// • Investigate twice. (To investigate, create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONSTABLE_ODO,
        "Constable Odo",
        "{3}{W/U}{W/U}",
        &["Shapeshifter", "Detective"],
        4,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::creature().opponent_controls(),
                    )],
                    tap_and_stun_counters(Objects::Target(0), Amount::Fixed(2)),
                ),
                (
                    vec![],
                    Effect::seq(vec![Effect::investigate(), Effect::investigate()]),
                ),
            ],
            false,
        )
        .with_text("When Constable Odo enters, choose one —"),
    )
}
