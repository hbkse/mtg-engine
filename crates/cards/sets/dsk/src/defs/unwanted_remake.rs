use crate::ids::UNWANTED_REMAKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Unwanted Remake: Destroy target creature. Its controller manifests dread. (That player looks at the top two cards of their library, then puts one onto the battlefield face down as a 2/2 creature and the other into their graveyard. If it's a creature card, it can be turned face up any time for its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNWANTED_REMAKE, "Unwanted Remake", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::manifest_dread_by(PlayerRef::ControllerOfTarget(0)),
        ]),
    )
}
