use crate::helpers::*;
use crate::ids::MONUMENTAL_HENGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::mana::ManaType::White;
use mtg_engine_core::target::ObjectFilter;

// Monumental Henge: This land enters tapped unless you control a Plains.
// {T}: Add {W}.
// {2}{W}{W}, {T}: Look at the top five cards of your library. You may reveal a historic card from among them and put it into your hand. Put the rest on the bottom of your library in a random order. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::land(MONUMENTAL_HENGE, "Monumental Henge")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent().subtype("Plains"),
        )))
        .with_ability(Ability::tap_for_mana(White))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{W}{W}"), Cost::Tap],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(5),
                    filter: ObjectFilter::card_in_library().historic(),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            )
            .with_text("{2}{W}{W}, {T}: Look at the top five cards of your library. You may reveal a historic card from among them and put it into your hand. Put the rest on the bottom of your library in a random order. (Artifacts, legendaries, and Sagas are historic.)"),
        )
}
