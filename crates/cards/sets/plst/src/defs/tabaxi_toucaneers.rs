use crate::ids::TABAXI_TOUCANEERS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Tabaxi Toucaneers: Flying
// Myriad (Whenever this creature attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TABAXI_TOUCANEERS,
        "Tabaxi Toucaneers",
        "{4}{W}",
        &["Cat", "Ranger"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::myriad())
}
