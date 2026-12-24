use crate::ids::TWIST_REALITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Twist Reality: Choose one —
// • Counter target spell.
// • Manifest dread. (Look at the top two cards of your library. Put one onto the battlefield face down as a 2/2 creature and the other into your graveyard. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(TWIST_REALITY, "Twist Reality", "{1}{U}{U}").modal(vec![
        (vec![TargetSpec::spell()], Effect::counter(0)),
        (vec![], Effect::manifest_dread()),
    ])
}
