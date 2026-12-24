use crate::ids::SANDWORM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sandworm: Haste
// When this creature enters, destroy target land. Its controller may search their library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SANDWORM, "Sandworm", "{4}{R}", &["Worm"], 5, 4)
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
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
                ]),
            )
            .with_text("When this creature enters, destroy target land. Its controller may search their library for a basic land card, put it onto the battlefield tapped, then shuffle."),
        )
}
