use crate::helpers::*;
use crate::ids::TPOL_VULCAN_REPRESENTATIVE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// T'Pol, Vulcan Representative: When T'Pol enters, tap target creature an opponent controls and put two stun counters on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TPOL_VULCAN_REPRESENTATIVE,
        "T'Pol, Vulcan Representative",
        "{4}{U}",
        &["Vulcan", "Scientist"],
        4,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls(),
            )],
            tap_and_stun_counters(Objects::Target(0), Amount::Fixed(2)),
        )
        .with_text("When T'Pol enters, tap target creature an opponent controls and put two stun counters on it."),
    )
}
