use crate::helpers::*;
use crate::ids::TAUNTING_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Taunting Sliver: Sliver creatures you control have "When this creature enters, goad target creature an opponent controls." (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAUNTING_SLIVER,
        "Taunting Sliver",
        "{3}{U}",
        &["Sliver"],
        3,
        3,
    )
    .with_ability(have(
        creatures_you_control().subtype("Sliver"),
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::goad(Objects::Target(0)),
        )
        .with_text("When this creature enters, goad target creature an opponent controls."),
    ))
}
