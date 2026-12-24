use crate::helpers::*;
use crate::ids::UNIVERSAL_SOLVENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Universal Solvent: {7}, {T}, Sacrifice this artifact: Destroy target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(UNIVERSAL_SOLVENT, "Universal Solvent", "{1}").with_ability(
        Ability::activated(
            vec![mana("{7}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{7}, {T}, Sacrifice this artifact: Destroy target permanent."),
    )
}
