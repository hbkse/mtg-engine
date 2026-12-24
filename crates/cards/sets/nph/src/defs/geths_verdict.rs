use crate::helpers::*;
use crate::ids::GETHS_VERDICT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Geth's Verdict: Target player sacrifices a creature of their choice and loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GETHS_VERDICT, "Geth's Verdict", "{B}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
            lose(1, PlayerRef::Target(0)),
        ]),
    )
}
