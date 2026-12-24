use crate::ids::GHOSTFORM;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ghostform: Up to two target creatures can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GHOSTFORM, "Ghostform", "{1}{U}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::restrict(Objects::EachTarget, Restriction::CantBeBlocked),
    )
}
