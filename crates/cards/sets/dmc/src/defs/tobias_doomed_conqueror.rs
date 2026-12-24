use crate::helpers::*;
use crate::ids::TOBIAS_DOOMED_CONQUEROR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;

// Tobias, Doomed Conqueror: Flash
// When Tobias dies, for each nontoken creature you controlled that died this turn, create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOBIAS_DOOMED_CONQUEROR,
        "Tobias, Doomed Conqueror",
        "{2}{W}{U}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("dmu", token_ids::ZOMBIE_2_2_BLACK),
                Amount::count_this_turn(EventFilter::dies(creatures_you_control().token(false))),
            ),
        )
        .with_text("When Tobias dies, for each nontoken creature you controlled that died this turn, create a 2/2 black Zombie creature token."),
    )
}
