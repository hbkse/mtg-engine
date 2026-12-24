use crate::helpers::*;
use crate::ids::JADAR_GHOULCALLER_OF_NEPHALIA;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Jadar, Ghoulcaller of Nephalia: At the beginning of your end step, if you control no creatures with decayed, create a 2/2 black Zombie creature token with decayed.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JADAR_GHOULCALLER_OF_NEPHALIA,
        "Jadar, Ghoulcaller of Nephalia",
        "{1}{B}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::Not(Box::new(you_control_one(
                ObjectFilter::creature().with_keyword(Keyword::Decayed).you_control(),
            ))),
            vec![],
            Effect::create_tokens(token("mid", token_ids::ZOMBIE_2_2_BLACK_DECAYED), 1),
        )
        .with_text("At the beginning of your end step, if you control no creatures with decayed, create a 2/2 black Zombie creature token with decayed."),
    )
}
