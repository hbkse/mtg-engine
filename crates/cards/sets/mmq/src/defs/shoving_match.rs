use crate::helpers::*;
use crate::ids::SHOVING_MATCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shoving Match: Until end of turn, all creatures gain "{T}: Tap target creature."
pub fn card() -> CardDefinition {
    // Rule 611.2c: the creatures on the battlefield as it resolves.
    CardDefinition::instant(SHOVING_MATCH, "Shoving Match", "{2}{U}").spell(
        vec![],
        Effect::gain_ability(
            Objects::Matching(ObjectFilter::creature()),
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("{T}: Tap target creature."),
        ),
    )
}
