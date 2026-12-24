use crate::helpers::*;
use crate::ids::TOBY_BEASTIE_BEFRIENDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Toby, Beastie Befriender: When Toby enters, create a 4/4 white Beast creature token with "This token can't attack or block alone."
// As long as you control four or more creature tokens, creature tokens you control have flying.
pub fn card() -> CardDefinition {
    let creature_tokens = || creatures_you_control().token(true);
    CardDefinition::creature(
        TOBY_BEASTIE_BEFRIENDER,
        "Toby, Beastie Befriender",
        "{2}{W}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("dsk", token_ids::BEAST_4_4_WHITE),
            1,
        ))
        .with_text("When Toby enters, create a 4/4 white Beast creature token with \"This token can't attack or block alone.\""),
    )
    .with_ability(self_static(
        control_at_least(creature_tokens(), 4),
        StaticAbility::GrantAbility {
            filter: creature_tokens(),
            ability: Box::new(Ability::Keyword(Flying)),
        },
    ))
}
