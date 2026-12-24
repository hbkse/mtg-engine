use crate::helpers::*;
use crate::ids::SKYLINE_CASCADE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::Blue;
use mtg_engine_core::target::TargetSpec;

// Skyline Cascade: This land enters tapped.
// When this land enters, target creature an opponent controls doesn't untap during its controller's next untap step.
// {T}: Add {U}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SKYLINE_CASCADE, "Skyline Cascade")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::this_enters(),
                vec![TargetSpec::object(opponents_creature())],
                Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
            )
            .with_text("When this land enters, target creature an opponent controls doesn't untap during its controller's next untap step."),
        )
        .with_ability(Ability::tap_for_mana(Blue))
}
