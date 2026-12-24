use crate::helpers::*;
use crate::ids::CORALHELM_CHRONICLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Coralhelm Chronicler: Whenever you cast a kicked spell, draw a card, then discard a card.
// When this creature enters, look at the top five cards of your library. You may reveal a card with a kicker ability from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CORALHELM_CHRONICLER, "Coralhelm Chronicler", "{2}{U}", &["Merfolk", "Wizard"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().kicked()),
                vec![],
                loot(),
            )
            .with_text("Whenever you cast a kicked spell, draw a card, then discard a card."),
        )
        .with_ability(
            Ability::when_enters(Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library()
                    .with_keyword_ability(KeywordAbility::Kicker, true),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            })
            .with_text("When this creature enters, look at the top five cards of your library. You may reveal a card with a kicker ability from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
        )
}
