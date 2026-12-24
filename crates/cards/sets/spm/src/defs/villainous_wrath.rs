use crate::helpers::*;
use crate::ids::VILLAINOUS_WRATH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Villainous Wrath: Target opponent loses life equal to the number of creatures they control. Then destroy all creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VILLAINOUS_WRATH, "Villainous Wrath", "{3}{B}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: count(ObjectFilter::creature().controlled_by_target(0)),
            },
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
        ]),
    )
}
