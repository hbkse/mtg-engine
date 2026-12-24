use crate::helpers::*;
use crate::ids::SALVAGE_SLASHER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Salvage Slasher: This creature gets +1/+0 for each artifact card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SALVAGE_SLASHER,
        "Salvage Slasher",
        "{1}{B}",
        &["Human", "Rogue"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Artifact)
                .you_own(),
        ),
        toughness: Amount::Fixed(0),
    }))
}
