use crate::ids::FLASH_OF_INSIGHT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, Together};

// Flash of Insight: Look at the top X cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order.
// Flashback—{1}{U}, Exile X blue cards from your graveyard. (You may cast this card from your graveyard for its flashback cost, then exile it. You can't exile Flash of Insight to pay for its own flashback cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLASH_OF_INSIGHT, "Flash of Insight", "{X}{1}{U}")
        .spell(
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryAmount(Amount::X),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
        )
        .with_ability(Ability::flashback("{1}{U}"))
        // Rules 107.3a / 601.2b: exactly X of them, X announced as it's cast.
        .with_ability(Ability::FlashbackAdditionalCost(Cost::ExileAnyNumber {
            filter: ObjectFilter::card_in_graveyard()
                .you_own()
                .color(Color::Blue),
            together: vec![Together::AtLeast(Amount::X), Together::AtMost(Amount::X)],
        }))
}
