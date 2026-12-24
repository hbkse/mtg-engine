use crate::helpers::*;
use crate::ids::WARCHIEF_GIANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Warchief Giant: Haste
// Myriad (Whenever this creature attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARCHIEF_GIANT,
        "Warchief Giant",
        "{3}{R}{R}",
        &["Giant", "Warrior"],
        5,
        3,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::myriad())
}
