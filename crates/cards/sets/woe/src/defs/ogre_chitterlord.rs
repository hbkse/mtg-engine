use crate::helpers::*;
use crate::ids::OGRE_CHITTERLORD;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Menace;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Ogre Chitterlord: Menace
// Whenever this creature enters or attacks, create two 1/1 black Rat creature tokens with "This token can't block." Then if you control five or more Rats, each Rat you control gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OGRE_CHITTERLORD,
        "Ogre Chitterlord",
        "{4}{R}{R}",
        &["Ogre", "Warrior"],
        6,
        5,
    )
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(
                    token("woe", token_ids::RAT_1_1_BLACK_THIS_TOKEN_CANT_BLOCK),
                    2,
                ),
                Effect::when(
                    control_at_least(ObjectFilter::permanent().subtype("Rat"), 5),
                    pump_all(
                        ObjectFilter::creature().subtype("Rat").you_control(),
                        Amount::Fixed(2),
                    ),
                ),
            ]),
        )
        .with_text("Whenever this creature enters or attacks, create two 1/1 black Rat creature tokens with \"This token can't block.\" Then if you control five or more Rats, each Rat you control gets +2/+0 until end of turn."),
    )
}
