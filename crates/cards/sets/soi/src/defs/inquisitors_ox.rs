use crate::helpers::*;
use crate::ids::INQUISITORS_OX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Inquisitor's Ox: Delirium — This creature gets +1/+0 and has vigilance as long as there are four or more card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(INQUISITORS_OX, "Inquisitor's Ox", "{3}{W}", &["Ox"], 2, 5)
        .with_ability(self_static(
            delirium(),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: mtg_engine_core::effect::Amount::Fixed(1),
                toughness: mtg_engine_core::effect::Amount::Fixed(0),
            },
        ))
        .with_ability(self_static(
            delirium(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Vigilance)),
            },
        ))
}
