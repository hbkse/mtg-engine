use crate::ids::PANIC_ATTACK;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Panic Attack: Up to three target creatures can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PANIC_ATTACK, "Panic Attack", "{2}{R}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(3))],
        Effect::restrict(Objects::EachTarget, Restriction::CantBlock),
    )
}
