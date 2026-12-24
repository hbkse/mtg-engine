use crate::helpers::*;
use crate::ids::ARCHON_OF_SUNS_GRACE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Archon of Sun's Grace: Flying, lifelink
// Pegasus creatures you control have lifelink.
// Constellation — Whenever an enchantment you control enters, create a 2/2 white Pegasus creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHON_OF_SUNS_GRACE,
        "Archon of Sun's Grace",
        "{2}{W}{W}",
        &["Archon"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(Ability::grant(
        ObjectFilter::creature().subtype("Pegasus").you_control(),
        Keyword::Lifelink,
    ))
    .with_ability(
        Ability::triggered(
            constellation(),
            vec![],
            Effect::create_tokens(token("thb", token_ids::PEGASUS_2_2_WHITE), 1),
        )
        .with_text("Constellation — Whenever an enchantment you control enters, create a 2/2 white Pegasus creature token with flying."),
    )
}
