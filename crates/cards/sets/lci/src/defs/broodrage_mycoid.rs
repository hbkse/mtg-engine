use crate::helpers::*;
use crate::ids::BROODRAGE_MYCOID;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Broodrage Mycoid: At the beginning of your end step, if you descended this turn, create a 1/1 black Fungus creature token with "This token can't block." (You descended if a permanent card was put into your graveyard from anywhere.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BROODRAGE_MYCOID,
        "Broodrage Mycoid",
        "{3}{B}",
        &["Fungus"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::descended_this_turn(),
            vec![],
            Effect::create_tokens(token("lci", token_ids::FUNGUS), 1),
        )
        .with_text("At the beginning of your end step, if you descended this turn, create a 1/1 black Fungus creature token with \"This token can't block.\""),
    )
}
