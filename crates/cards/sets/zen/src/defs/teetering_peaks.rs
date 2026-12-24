use crate::ids::TEETERING_PEAKS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Teetering Peaks: This land enters tapped.
// When this land enters, target creature gets +2/+0 until end of turn.
// {T}: Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::land(TEETERING_PEAKS, "Teetering Peaks")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                Effect::pump(0, 2, 0),
            )
            .with_text("When this land enters, target creature gets +2/+0 until end of turn."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Red))
}
