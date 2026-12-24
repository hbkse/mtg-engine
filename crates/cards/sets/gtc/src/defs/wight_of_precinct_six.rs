use crate::helpers::*;
use crate::ids::WIGHT_OF_PRECINCT_SIX;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Wight of Precinct Six: This creature gets +1/+1 for each creature card in your opponents' graveyards.
pub fn card() -> CardDefinition {
    let cards = count(
        ObjectFilter::card_in_graveyard()
            .with_type(CardType::Creature)
            .opponent_controls(),
    );
    CardDefinition::creature(
        WIGHT_OF_PRECINCT_SIX,
        "Wight of Precinct Six",
        "{1}{B}",
        &["Zombie"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: cards.clone(),
        toughness: cards,
    }))
}
