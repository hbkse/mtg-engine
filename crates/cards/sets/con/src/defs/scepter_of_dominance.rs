use crate::helpers::*;
use crate::ids::SCEPTER_OF_DOMINANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Scepter of Dominance: {W}, {T}: Tap target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SCEPTER_OF_DOMINANCE, "Scepter of Dominance", "{1}{W}{W}")
        .with_ability(
            Ability::activated(
                vec![mana("{W}"), Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("{W}, {T}: Tap target permanent."),
        )
}
