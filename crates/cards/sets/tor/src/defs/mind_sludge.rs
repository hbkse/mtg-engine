use crate::helpers::*;
use crate::ids::MIND_SLUDGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mind Sludge: Target player discards a card for each Swamp you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIND_SLUDGE, "Mind Sludge", "{4}{B}").spell(
        vec![TargetSpec::player()],
        Effect::Discard {
            player: PlayerRef::Target(0),
            count: Some(count(
                ObjectFilter::permanent().subtype("Swamp").you_control(),
            )),
        },
    )
}
