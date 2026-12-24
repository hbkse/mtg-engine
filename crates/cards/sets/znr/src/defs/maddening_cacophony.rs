use crate::helpers::*;
use crate::ids::MADDENING_CACOPHONY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Maddening Cacophony: Kicker {3}{U}
// Each opponent mills eight cards. If this spell was kicked, instead each opponent mills half their library, rounded up.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MADDENING_CACOPHONY, "Maddening Cacophony", "{1}{U}")
        .with_ability(Ability::kicker("{3}{U}"))
        .spell(
            vec![],
            Effect::if_else(
                Condition::Kicked,
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::Mill {
                        player: PlayerRef::ThatPlayer,
                        count: Amount::Half {
                            of: Box::new(count(
                                ObjectFilter::card_in_library()
                                    .owned_by(ControllerFilter::ThatPlayer),
                            )),
                            round_up: true,
                        },
                    }),
                },
                Effect::Mill {
                    player: PlayerRef::EachOpponent,
                    count: Amount::Fixed(8),
                },
            ),
        )
}
