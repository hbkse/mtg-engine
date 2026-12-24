use crate::helpers::*;
use crate::ids::OATHSWORN_VAMPIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Oathsworn Vampire: This creature enters tapped.
// You may cast this card from your graveyard if you gained life this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OATHSWORN_VAMPIRE,
        "Oathsworn Vampire",
        "{1}{B}",
        &["Vampire", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::enters_tapped())
    .with_ability(Ability::CastFromGraveyardIf(gained_life_this_turn()))
}
