use crate::helpers::*;
use crate::ids::SVELLA_ICE_SHAPER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Svella, Ice Shaper: {3}, {T}: Create a colorless snow artifact token named Icy Manalith with "{T}: Add one mana of any color."
// {6}{R}{G}, {T}: Look at the top four cards of your library. You may cast a spell from among them without paying its mana cost. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SVELLA_ICE_SHAPER,
        "Svella, Ice Shaper",
        "{1}{R}{G}",
        &["Troll", "Warrior"],
        2,
        4,
    )
    .legendary()
    .with_supertype(Supertype::Snow)
    .with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![],
            Effect::create_tokens(token("khm", token_ids::ICY_MANALITH), 1),
        )
        .with_text("{3}, {T}: Create a colorless snow artifact token named Icy Manalith with \"{T}: Add one mana of any color.\""),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{6}{R}{G}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::SetX(Amount::Fixed(4)),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(Amount::X),
                    filter: ObjectFilter::card_in_library().not_type(CardType::Land),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                Effect::CastIfAble {
less: 0,
                    what: Objects::named("taken"),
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
                }.named("cast"),
                Effect::PutIntoLibrary {
                    what: Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Minus(
                            Box::new(Amount::X),
                            Box::new(Amount::named("cast")),
                        )),
                    },
                    position: LibraryPosition::BottomInRandomOrder,
                },
            ]),
        )
        .with_text("{6}{R}{G}, {T}: Look at the top four cards of your library. You may cast a spell from among them without paying its mana cost. Put the rest on the bottom of your library in a random order."),
    )
}
