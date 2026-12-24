use crate::helpers::*;
use crate::ids::FORCE_AWAY;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Force Away: Return target creature to its owner's hand.
// Ferocious — If you control a creature with power 4 or greater, you may draw a card. If you do, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FORCE_AWAY, "Force Away", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::when(ferocious(), may_draw_then_discard()),
        ]),
    )
}
