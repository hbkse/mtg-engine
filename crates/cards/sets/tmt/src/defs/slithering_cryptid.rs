use crate::helpers::*;
use crate::ids::SLITHERING_CRYPTID;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Slithering Cryptid: When this creature enters, create a Mutagen token. (It's an artifact with "{1}, {T}, Sacrifice this token: Put a +1/+1 counter on target creature. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLITHERING_CRYPTID,
        "Slithering Cryptid",
        "{2}{G/U}",
        &["Fish", "Mutant"],
        2,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("tmt", token_ids::MUTAGEN), 1))
            .with_text("When this creature enters, create a Mutagen token."),
    )
}
