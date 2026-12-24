use crate::helpers::*;
use crate::ids::SOUL_CONDUIT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Soul Conduit: {6}, {T}: Two target players exchange life totals.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SOUL_CONDUIT, "Soul Conduit", "{6}").with_ability(
        Ability::activated(
            vec![mana("{6}"), Cost::Tap],
            vec![
                TargetSpec::player(),
                TargetSpec::player().different_from_target(0),
            ],
            Effect::ExchangeLifeTotals {
                a: PlayerRef::Target(0),
                b: PlayerRef::Target(1),
            },
        )
        .with_text("{6}, {T}: Two target players exchange life totals."),
    )
}
