use crate::helpers::*;
use crate::ids::NIMANA_SKITTER_SNEAK;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Nimana Skitter-Sneak: As long as an opponent has eight or more cards in their graveyard, this creature gets +1/+0 and has menace.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIMANA_SKITTER_SNEAK,
        "Nimana Skitter-Sneak",
        "{3}{B}",
        &["Human", "Rogue"],
        3,
        4,
    )
    .with_ability(self_static(
        opponent_has_eight_in_graveyard(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(self_static(
        opponent_has_eight_in_graveyard(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Menace)),
        },
    ))
}
