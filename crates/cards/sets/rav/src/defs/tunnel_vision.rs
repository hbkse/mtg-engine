use crate::helpers::*;
use crate::ids::TUNNEL_VISION;
use mtg_engine_core::ability::EnterChoiceKind;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Condition, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Tunnel Vision: Choose a card name. Target player reveals cards from the top of their library until a card with that name is revealed. If it is, that player puts the rest of the revealed cards into their graveyard and puts the card with the chosen name on top of their library. Otherwise, the player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TUNNEL_VISION, "Tunnel Vision", "{5}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::ChooseCardName(EnterChoiceKind::CardName),
            Effect::if_else(
                // Without the card nothing is milled: the library is shuffled.
                Condition::AmountAtLeast {
                    amount: count(
                        ObjectFilter::card_in_library()
                            .chosen_name()
                            .owned_by(ControllerFilter::TargetPlayer(0)),
                    ),
                    n: 1,
                },
                Effect::RevealUntil {
                    player: PlayerRef::Target(0),
                    filter: ObjectFilter::card_in_library().chosen_name(),
                    destination: CardDestination::TopOfLibrary,
                    rest: RestDestination::Graveyard,
                    count: None,
                    choose: None,
                },
                Effect::Shuffle {
                    player: PlayerRef::Target(0),
                },
            ),
        ]),
    )
}
