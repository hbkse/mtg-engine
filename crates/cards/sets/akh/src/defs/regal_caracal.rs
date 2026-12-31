use crate::helpers::*;
use crate::ids::REGAL_CARACAL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Regal Caracal: Other Cats you control get +1/+1 and have lifelink. When this creature enters, create two 1/1 white Cat creature tokens with lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(REGAL_CARACAL, "Regal Caracal", "{3}{W}{W}", &["Cat"], 3, 3)
        .with_ability(Ability::anthem(
            ObjectFilter::permanent().you_control().subtype("Cat").other(),
            1,
            1,
        ))
        .with_ability(Ability::grant(
            ObjectFilter::permanent().you_control().subtype("Cat").other(),
            Lifelink,
        ))
        .with_ability(Ability::when_enters(Effect::create_tokens(
            token("fdn", token_ids::CAT_1_1_WHITE_LIFELINK),
            2,
        )).with_text("When this creature enters, create two 1/1 white Cat creature tokens with lifelink."))
}
