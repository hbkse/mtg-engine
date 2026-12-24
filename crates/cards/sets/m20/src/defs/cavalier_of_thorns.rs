use crate::ids::CAVALIER_OF_THORNS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cavalier of Thorns: Reach
// When this creature enters, reveal the top five cards of your library. Put a land card from among them onto the battlefield and the rest into your graveyard.
// When this creature dies, you may exile it. If you do, put another target card from your graveyard on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAVALIER_OF_THORNS,
        "Cavalier of Thorns",
        "{2}{G}{G}{G}",
        &["Elemental", "Knight"],
        5,
        6,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Reveal(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(5)),
            }),
            // "A land card": one if there is one (the minimum is capped at
            // the candidates).
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                min: 1,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
        ]))
        .with_text("When this creature enters, reveal the top five cards of your library. Put a land card from among them onto the battlefield and the rest into your graveyard."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_own().other(),
            )],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::This).named("exiled"),
                    // "If you do": only if it was exiled.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("exiled"),
                            n: 1,
                        },
                        Effect::PutIntoLibrary {
                            what: Objects::Target(0),
                            position: LibraryPosition::Top,
                        },
                    ),
                ])),
            },
        )
        .with_text("When this creature dies, you may exile it. If you do, put another target card from your graveyard on top of your library."),
    )
}
