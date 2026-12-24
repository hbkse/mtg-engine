use crate::helpers::*;
use crate::ids::BENTHICORE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Benthicore: When this creature enters, create two 1/1 blue Merfolk Wizard creature tokens.
// Tap two untapped Merfolk you control: Untap this creature. It gains shroud until end of turn. (It can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BENTHICORE, "Benthicore", "{6}{U}", &["Elemental"], 5, 5)
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("lrw", token_ids::MERFOLK_WIZARD),
                2,
            ))
            .with_text("When this creature enters, create two 1/1 blue Merfolk Wizard creature tokens."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(ObjectFilter::permanent().subtype("Merfolk").you_control(), 2)],
                vec![],
                Effect::seq(vec![
                    Effect::Untap(Objects::This),
                    Effect::gain_keyword(Objects::This, Keyword::Shroud),
                ]),
            )
            .with_text("Tap two untapped Merfolk you control: Untap this creature. It gains shroud until end of turn."),
        )
}
