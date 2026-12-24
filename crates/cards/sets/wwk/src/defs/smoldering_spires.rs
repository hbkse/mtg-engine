use crate::ids::SMOLDERING_SPIRES;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Smoldering Spires: This land enters tapped.
// When this land enters, target creature can't block this turn.
// {T}: Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SMOLDERING_SPIRES, "Smoldering Spires")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                Effect::restrict(Objects::Target(0), Restriction::CantBlock),
            )
            .with_text("When this land enters, target creature can't block this turn."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Red))
}
