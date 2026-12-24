use crate::helpers::*;
use crate::ids::FROSTFIST_STRIDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Frostfist Strider: Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// When this creature enters, tap target creature an opponent controls and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FROSTFIST_STRIDER,
        "Frostfist Strider",
        "{3}{U}{U}",
        &["Elemental", "Giant"],
        4,
        4,
    )
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            tap_and_stun(Objects::Target(0)),
        )
        .with_text("When this creature enters, tap target creature an opponent controls and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)"),
    )
}
