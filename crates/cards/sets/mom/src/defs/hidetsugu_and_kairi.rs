use crate::ids::HIDETSUGU_AND_KAIRI;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, LibraryPosition, Objects, PlayerRef,
    Quantity, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hidetsugu and Kairi: Flying
// When Hidetsugu and Kairi enters, draw three cards, then put two cards from your hand on top of your library in any order.
// When Hidetsugu and Kairi dies, exile the top card of your library. Target opponent loses life equal to its mana value. If it's an instant or sorcery card, you may cast it without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIDETSUGU_AND_KAIRI,
        "Hidetsugu and Kairi",
        "{2}{U}{U}{B}",
        &["Ogre", "Demon", "Dragon"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::draw(3),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().you_own(),
                min: 2,
                max: 2,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                together: vec![],
            }.named("taken"),
            Effect::PutIntoLibrary {
                what: Objects::named("taken"),
                position: LibraryPosition::TopInAnyOrder,
            },
        ]))
        .with_text("When Hidetsugu and Kairi enters, draw three cards, then put two cards from your hand on top of your library in any order."),
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_dies(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }).named("exiled"),
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::named("exiled"),
                        what: Quantity::ManaValue,
                    },
                },
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("exiled"),
                        filter: ObjectFilter::card_in_exile()
                            .any_type(&[CardType::Instant, CardType::Sorcery]),
                    },
                    Effect::CastIfAble {
less: 0,
                        what: Objects::named("exiled"),
                        player: PlayerRef::Controller,
                        free: true,
                        optional: true,
                        exiled_instead_of_graveyard: false,
                        cost: None,
                        any_mana: false,
                        transformed: false,
                        face_down: false,
                        spell_max_mana_value: None,
                        spells: None,
                    },
                ),
            ]),
        )
        .with_text("When Hidetsugu and Kairi dies, exile the top card of your library. Target opponent loses life equal to its mana value. If it's an instant or sorcery card, you may cast it without paying its mana cost."),
    )
}
