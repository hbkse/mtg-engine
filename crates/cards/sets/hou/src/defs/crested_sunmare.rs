use crate::helpers::*;
use crate::ids::CRESTED_SUNMARE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Crested Sunmare: Other Horses you control have indestructible.
// At the beginning of each end step, if you gained life this turn, create a 5/5 white Horse creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRESTED_SUNMARE, "Crested Sunmare", "{3}{W}{W}", &["Horse"], 5, 5)
    .with_ability(Ability::grant(
        ObjectFilter::permanent().subtype("Horse").you_control().other(),
        Keyword::Indestructible,
    ))
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            gained_life_this_turn(),
            vec![],
            Effect::create_tokens(token("hou", token_ids::HORSE_5_5_WHITE), 1),
        )
        .with_text("At the beginning of each end step, if you gained life this turn, create a 5/5 white Horse creature token."),
    )
}
