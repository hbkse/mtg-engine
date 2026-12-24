use crate::helpers::*;
use crate::ids::HERALD_OF_AMITY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Herald of Amity: Flying
// When this creature enters, exile the top eight cards of your library. You may cast an Aura spell from among them without paying its mana cost. Then put the rest on the bottom of your library in a random order.
// Whenever this creature attacks, it gets +X/+X until end of turn, where X is the number of Auras you control.
pub fn card() -> CardDefinition {
    let auras = || count(ObjectFilter::permanent().subtype("Aura").you_control());
    // Those still in exile.
    let exiled =
        || Objects::Matching(ObjectFilter::card_in_exile().among(Objects::named("exiled")));
    CardDefinition::creature(HERALD_OF_AMITY, "Herald of Amity", "{3}{W}", &["Griffin"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(8)),
                })
                .named("exiled"),
                // Rule 608.2g.
                Effect::may_cast(exiled(), true)
                    .casting_spells(ObjectFilter::spell().subtype("Aura")),
                Effect::PutIntoLibrary {
                    what: exiled(),
                    position: LibraryPosition::BottomInRandomOrder,
                },
            ]))
            .with_text("When this creature enters, exile the top eight cards of your library. You may cast an Aura spell from among them without paying its mana cost. Then put the rest on the bottom of your library in a random order."),
        )
        .with_ability(
            Ability::when_attacks(Effect::Pump {
                what: Objects::This,
                power: auras(),
                toughness: auras(),
            })
            .with_text("Whenever this creature attacks, it gets +X/+X until end of turn, where X is the number of Auras you control."),
        )
}
