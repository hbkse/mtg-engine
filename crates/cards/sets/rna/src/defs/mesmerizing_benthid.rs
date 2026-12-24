use crate::helpers::*;
use crate::ids::MESMERIZING_BENTHID;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Mesmerizing Benthid: When this creature enters, create two 0/2 blue Illusion creature tokens with "Whenever this token blocks a creature, that creature doesn't untap during its controller's next untap step."
// This creature has hexproof as long as you control an Illusion.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MESMERIZING_BENTHID,
        "Mesmerizing Benthid",
        "{3}{U}{U}",
        &["Octopus"],
        4,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("rna", token_ids::ILLUSION_0_2_BLUE),
            2,
        ))
        .with_text("When this creature enters, create two 0/2 blue Illusion creature tokens with \"Whenever this token blocks a creature, that creature doesn't untap during its controller's next untap step.\""),
    )
    .with_ability(self_static(
        you_control_one(ObjectFilter::permanent().subtype("Illusion").you_control()),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
        },
    ))
}
