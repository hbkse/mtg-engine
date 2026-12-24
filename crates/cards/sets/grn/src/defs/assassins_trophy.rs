use crate::ids::ASSASSINS_TROPHY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Assassin's Trophy: Destroy target permanent an opponent controls. Its controller may search their library for a basic land card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ASSASSINS_TROPHY, "Assassin's Trophy", "{B}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().opponent_controls(),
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
        ]),
    )
}
