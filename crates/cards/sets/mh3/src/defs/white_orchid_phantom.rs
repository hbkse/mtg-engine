use crate::ids::WHITE_ORCHID_PHANTOM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// White Orchid Phantom: Flying, first strike
// When this creature enters, destroy up to one target nonbasic land. Its controller may search their library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WHITE_ORCHID_PHANTOM, "White Orchid Phantom", "{W}{W}", &["Spirit", "Knight"], 2, 2)
        .with_keywords(&[Keyword::Flying, Keyword::FirstStrike])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .not_supertype(Supertype::Basic),
                )
                .optional()],
                Effect::seq(vec![
                    Effect::Destroy(Objects::Target(0)),
                    // Whether or not it was destroyed (ruling).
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
            .with_text("When this creature enters, destroy up to one target nonbasic land. Its controller may search their library for a basic land card, put it onto the battlefield tapped, then shuffle."),
        )
}
