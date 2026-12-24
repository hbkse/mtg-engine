use crate::ids::LAY_BARE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lay Bare: Counter target spell. Look at its controller's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LAY_BARE, "Lay Bare", "{2}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::ForEachPlayer {
                players: PlayerRef::ControllerOfTarget(0),
                effect: Box::new(Effect::LookAt {
                    what: Objects::Matching(
                        ObjectFilter::card_in_hand().owned_by(ControllerFilter::ThatPlayer),
                    ),
                    player: PlayerRef::Controller,
                }),
            },
        ]),
    )
}
