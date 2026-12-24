use crate::ids::GISHATH_SUNS_AVATAR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Gishath, Sun's Avatar: Vigilance, trample, haste
// Whenever Gishath deals combat damage to a player, reveal that many cards from the top of your library. Put any number of Dinosaur creature cards from among them onto the battlefield and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GISHATH_SUNS_AVATAR,
        "Gishath, Sun's Avatar",
        "{5}{R}{G}{W}",
        &["Dinosaur", "Avatar"],
        7,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Trample, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::EventAmount),
                }),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(Amount::EventAmount),
                    filter: ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .subtype("Dinosaur"),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            ]),
        )
        .with_text("Whenever Gishath deals combat damage to a player, reveal that many cards from the top of your library. Put any number of Dinosaur creature cards from among them onto the battlefield and the rest on the bottom of your library in a random order."),
    )
}
