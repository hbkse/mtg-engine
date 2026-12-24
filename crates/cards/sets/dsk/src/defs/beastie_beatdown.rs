use crate::helpers::*;
use crate::ids::BEASTIE_BEATDOWN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Beastie Beatdown: Choose target creature you control and target creature an opponent controls.
// Delirium — If there are four or more card types among cards in your graveyard, put two +1/+1 counters on the creature you control.
// The creature you control deals damage equal to its power to the creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BEASTIE_BEATDOWN, "Beastie Beatdown", "{R}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(opponents_creature()),
        ],
        Effect::seq(vec![
            Effect::when(delirium(), plus_one(Objects::Target(0), 2)),
            deals_its(0, 1, Quantity::Power),
        ]),
    )
}
