use crate::helpers::*;
use crate::ids::CALLER_OF_THE_CLAW;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Caller of the Claw: Flash
// When this creature enters, create a 2/2 green Bear creature token for each nontoken creature put into your graveyard from the battlefield this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CALLER_OF_THE_CLAW,
        "Caller of the Claw",
        "{2}{G}",
        &["Elf"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::when_enters(Effect::create_tokens_for(
            PlayerRef::Controller,
            token("lgn", token_ids::BEAR_2_2_GREEN),
            Amount::count_this_turn(EventFilter::dies(
                ObjectFilter::creature().token(false).you_own(),
            )),
        ))
        .with_text("When this creature enters, create a 2/2 green Bear creature token for each nontoken creature put into your graveyard from the battlefield this turn."),
    )
}
