use crate::helpers::*;
use crate::ids::GENESIS_DEVICE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Genesis Device: When Genesis Device enters, search your library for a basic land card or Planet card, put it onto the battlefield tapped, then shuffle.
// {3}{G}{G}, {T}, Sacrifice Genesis Device: Sacrifice any number of lands you control, then search your library for up to that many land cards, put them onto the battlefield tapped, then shuffle. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GENESIS_DEVICE, "Genesis Device", "{2}{G}")
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::search_library(
                ObjectFilter::card_in_library().any_of(vec![
                    ObjectFilter::basic_land_card_in_library(),
                    ObjectFilter::card_in_library().subtype("Planet"),
                ]),
                1,
                CardDestination::BattlefieldTapped,
            ))
            .with_text("When Genesis Device enters, search your library for a basic land card or Planet card, put it onto the battlefield tapped, then shuffle."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{3}{G}{G}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    // Rule 107.1c: "any number" may be none.
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                        count: Amount::Fixed(i32::MAX),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }.named("chosen"),
                    Effect::sacrifice(Objects::named("chosen")).named("sacrificed"),
                    Effect::Search {
                        shuffle: true,
                        filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                        max: Amount::named("sacrificed"),
                        together: vec![],
                        destination: CardDestination::BattlefieldTapped,
                    },
                ]),
            )
            .with_text("{3}{G}{G}, {T}, Sacrifice Genesis Device: Sacrifice any number of lands you control, then search your library for up to that many land cards, put them onto the battlefield tapped, then shuffle. Activate only as a sorcery."),
        )
}
