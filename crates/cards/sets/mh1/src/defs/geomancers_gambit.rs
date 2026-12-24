use crate::helpers::*;
use crate::ids::GEOMANCERS_GAMBIT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Geomancer's Gambit: Destroy target land. Its controller may search their library for a basic land card, put it onto the battlefield, then shuffle.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GEOMANCERS_GAMBIT, "Geomancer's Gambit", "{2}{R}").spell(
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
                        destination: CardDestination::Battlefield,
                    }),
                }),
            },
            Effect::draw(1),
        ]),
    )
}
