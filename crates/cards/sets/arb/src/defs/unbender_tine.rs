use crate::ids::UNBENDER_TINE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Unbender Tine: {T}: Untap another target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(UNBENDER_TINE, "Unbender Tine", "{2}{W}{U}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent().other())],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{T}: Untap another target permanent."),
    )
}
