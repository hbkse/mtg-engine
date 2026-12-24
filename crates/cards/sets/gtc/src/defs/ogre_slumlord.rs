use crate::helpers::*;
use crate::ids::OGRE_SLUMLORD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Ogre Slumlord: Whenever another nontoken creature dies, you may create a 1/1 black Rat creature token.
// Rats you control have deathtouch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OGRE_SLUMLORD,
        "Ogre Slumlord",
        "{3}{B}{B}",
        &["Ogre", "Rogue"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().token(false).other()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::create_tokens(
                    token("gtc", token_ids::RAT_1_1_BLACK),
                    1,
                )),
            },
        )
        .with_text("Whenever another nontoken creature dies, you may create a 1/1 black Rat creature token."),
    )
    .with_ability(Ability::grant(
        ObjectFilter::permanent().subtype("Rat").you_control(),
        Keyword::Deathtouch,
    ))
}
