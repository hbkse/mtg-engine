use crate::ids::YAVIMAYA_DRYAD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Yavimaya Dryad: Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
// When this creature enters, you may search your library for a Forest card, put it onto the battlefield tapped under target player's control, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(YAVIMAYA_DRYAD, "Yavimaya Dryad", "{1}{G}{G}", &["Dryad"], 2, 1)
        .with_keywords(&[Keyword::Forestwalk])
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::this_enters(),
                vec![TargetSpec::player()],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::Search {
                            shuffle: true,
                            filter: ObjectFilter::card_in_library().subtype("Forest"),
                            max: Amount::Fixed(1),
                            together: vec![],
                            destination: CardDestination::Stay,
                        }.named("found"),
                        Effect::PutOntoBattlefield {
                            what: Objects::named("found"),
                            owner_controls: false,
                            under: Some(PlayerRef::Target(0)),
                            attached_to: None,
                            tapped: true,
                            counters: vec![],
                        },
                    ])),
                },
            )
            .with_text("When this creature enters, you may search your library for a Forest card, put it onto the battlefield tapped under target player's control, then shuffle."),
        )
}
