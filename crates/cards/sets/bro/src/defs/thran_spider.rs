use crate::helpers::*;
use crate::ids::THRAN_SPIDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Reach, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thran Spider: Reach
// When this creature enters, you and target opponent each create a tapped Powerstone token.
// {7}: Look at the top four cards of your library. You may reveal an artifact card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THRAN_SPIDER, "Thran Spider", "{3}", &["Spider"], 2, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Reach])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::opponent()],
                Effect::create_together(vec![
                    create_powerstones(1),
                    Effect::create_tokens_for(
                        PlayerRef::Target(0),
                        token("bro", token_ids::POWERSTONE),
                        Amount::Fixed(1),
                    )
                    .tapped(),
                ]),
            )
            .with_text("When this creature enters, you and target opponent each create a tapped Powerstone token."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{7}")],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(4),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Artifact),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            )
            .with_text("{7}: Look at the top four cards of your library. You may reveal an artifact card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
        )
}
