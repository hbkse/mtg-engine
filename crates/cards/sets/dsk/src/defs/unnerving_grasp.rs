use crate::helpers::*;
use crate::ids::UNNERVING_GRASP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Unnerving Grasp: Return up to one target nonland permanent to its owner's hand. Manifest dread. (Look at the top two cards of your library. Put one onto the battlefield face down as a 2/2 creature and the other into your graveyard. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNNERVING_GRASP, "Unnerving Grasp", "{2}{U}").spell(
        vec![TargetSpec::object(nonland_permanent()).optional()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::manifest_dread(),
        ]),
    )
}
