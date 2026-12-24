use crate::helpers::*;
use crate::ids::CALLER_OF_THE_PACK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Caller of the Pack: Trample
// Myriad (Whenever this creature attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CALLER_OF_THE_PACK,
        "Caller of the Pack",
        "{5}{G}{G}",
        &["Beast"],
        8,
        6,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::myriad())
}
