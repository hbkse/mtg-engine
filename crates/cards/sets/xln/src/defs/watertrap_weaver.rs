use crate::helpers::*;
use crate::ids::WATERTRAP_WEAVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Watertrap Weaver: When this creature enters, tap target creature an opponent controls. That creature doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WATERTRAP_WEAVER,
        "Watertrap Weaver",
        "{2}{U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
            ]),
        )
        .with_text("When this creature enters, tap target creature an opponent controls. That creature doesn't untap during its controller's next untap step."),
    )
}
