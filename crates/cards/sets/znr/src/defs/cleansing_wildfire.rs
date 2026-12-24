use crate::ids::CLEANSING_WILDFIRE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cleansing Wildfire: Destroy target land. Its controller may search their library for a basic land card, put it onto the battlefield tapped, then shuffle.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CLEANSING_WILDFIRE, "Cleansing Wildfire", "{1}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::ForEachPlayer {
                players: PlayerRef::ControllerOfTarget(0),
                effect: Box::new(Effect::Optional {
                    effect: Box::new(Effect::Search {
                        shuffle: true,
                        filter: ObjectFilter::basic_land_card_in_library(),
                        max: Amount::Fixed(1),
                        together: vec![],
                        destination: CardDestination::BattlefieldTapped,
                    }),
                }),
            },
            Effect::draw(1),
        ]),
    )
}
