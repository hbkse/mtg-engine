use crate::helpers::*;
use crate::ids::FOUL_EMISSARY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;

// Foul Emissary: When this creature enters, look at the top four cards of your library. You may reveal a creature card from among them and put it into your hand. Put the rest on the bottom of your library in any order.
// When you sacrifice this creature while casting a spell with emerge, create a 3/2 colorless Eldrazi Horror creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FOUL_EMISSARY, "Foul Emissary", "{2}{G}", &["Human", "Horror"], 1, 1)
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(4),
            filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
            min: 0,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryAnyOrder,
            together: vec![],
        })
        .with_text("When this creature enters, look at the top four cards of your library. You may reveal a creature card from among them and put it into your hand. Put the rest on the bottom of your library in any order."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed_to_emerge(),
            vec![],
            Effect::create_tokens(token("emn", token_ids::ELDRAZI_HORROR), 1),
        )
        .with_text("When you sacrifice this creature while casting a spell with emerge, create a 3/2 colorless Eldrazi Horror creature token."),
    )
}
