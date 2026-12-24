use crate::ids::DECLARE_DOMINANCE;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Declare Dominance: Target creature gets +3/+3 until end of turn. All creatures able to block it this turn do so.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DECLARE_DOMINANCE, "Declare Dominance", "{3}{G}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 3, 3),
            // Rule 509.1c: a requirement for every creature able to block it.
            Effect::restrict(Objects::Target(0), Restriction::AllAbleToBlockDoSo),
        ]),
    )
}
