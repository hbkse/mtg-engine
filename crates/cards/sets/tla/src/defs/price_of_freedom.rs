use crate::ids::PRICE_OF_FREEDOM;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Price of Freedom: Destroy target artifact or land an opponent controls. Its controller may search their library for a basic land card, put it onto the battlefield tapped, then shuffle.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PRICE_OF_FREEDOM, "Price of Freedom", "{1}{R}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .any_type(&[Artifact, Land])
                    .opponent_controls(),
            )],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                // Rule 701.23a: its controller searches their own library,
                // if they choose to.
                Effect::ForEachPlayer {
                    players: PlayerRef::ControllerOfTarget(0),
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::search_library(
                            ObjectFilter::basic_land_card_in_library(),
                            1,
                            CardDestination::BattlefieldTapped,
                        )),
                    }),
                },
                Effect::draw(1),
            ]),
        )
}
