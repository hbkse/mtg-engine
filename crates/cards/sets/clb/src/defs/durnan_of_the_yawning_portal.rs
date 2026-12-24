use crate::helpers::*;
use crate::ids::DURNAN_OF_THE_YAWNING_PORTAL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayTerms, PlayUntil,
    PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Durnan of the Yawning Portal: Whenever Durnan attacks, look at the top four cards of your library. You may exile a creature card from among them. Put the rest on the bottom of your library in any order. For as long as that card remains exiled, you may cast it. That spell has undaunted. (It costs {1} less to cast for each opponent.)
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DURNAN_OF_THE_YAWNING_PORTAL, "Durnan of the Yawning Portal", "{3}{G}", &["Human", "Warrior"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::ChooseABackground])
        .with_ability(
            Ability::when_attacks(Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(4),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Exile,
                    rest: RestDestination::BottomOfLibraryAnyOrder,
                    together: vec![],
                }
                .named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: false,
                    cast_only: true,
                    terms: PlayTerms {
                        // Rule 702.125a: undaunted.
                        less: Some(Amount::CountPlayers {
                            players: PlayerRef::EachOpponent,
                            condition: Box::new(Condition::All(vec![])),
                        }),
                        ..PlayTerms::default()
                    },
                },
            ]))
            .with_text("Whenever Durnan attacks, look at the top four cards of your library. You may exile a creature card from among them. Put the rest on the bottom of your library in any order. For as long as that card remains exiled, you may cast it. That spell has undaunted."),
        )
}
