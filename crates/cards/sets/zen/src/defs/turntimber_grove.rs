use crate::ids::TURNTIMBER_GROVE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Turntimber Grove: This land enters tapped.
// When this land enters, target creature gets +1/+1 until end of turn.
// {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::land(TURNTIMBER_GROVE, "Turntimber Grove")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                Effect::pump(0, 1, 1),
            )
            .with_text("When this land enters, target creature gets +1/+1 until end of turn."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Green))
}
