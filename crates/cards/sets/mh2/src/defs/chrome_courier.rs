use crate::ids::CHROME_COURIER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Chrome Courier: Flying
// When this creature enters, reveal the top two cards of your library. Put one of them into your hand and the other into your graveyard. If you put an artifact card into your hand this way, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHROME_COURIER, "Chrome Courier", "{1}{W}{U}", &["Thopter"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(2)),
                }),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(2),
                    filter: ObjectFilter::card_in_library(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Graveyard,
                    together: vec![],
                }
                .named("taken"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("taken"),
                        filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
                    },
                    Effect::gain_life(3),
                ),
            ]))
            .with_text("When this creature enters, reveal the top two cards of your library. Put one of them into your hand and the other into your graveyard. If you put an artifact card into your hand this way, you gain 3 life."),
        )
}
