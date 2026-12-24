use crate::helpers::*;
use crate::ids::LYEV_DECREE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Lyev Decree: Detain up to two target creatures your opponents control. (Until your next turn, those creatures can't attack or block and their activated abilities can't be activated.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LYEV_DECREE, "Lyev Decree", "{1}{W}").spell(
        vec![TargetSpec::object(opponents_creature()).up_to(Amount::Fixed(2))],
        Effect::detain(Objects::EachTarget),
    )
}
