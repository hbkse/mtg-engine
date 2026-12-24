use crate::ids::TIAMATS_FANATICS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Tiamat's Fanatics: Haste
// Myriad (Whenever this creature attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIAMATS_FANATICS,
        "Tiamat's Fanatics",
        "{4}{R}",
        &["Dragon", "Warrior"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::myriad())
}
