use crate::helpers::*;
use crate::ids::PARANOID_PARISH_BLADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::*;

// Paranoid Parish-Blade: Delirium — This creature gets +1/+0 and has first strike as long as there are four or more card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PARANOID_PARISH_BLADE,
        "Paranoid Parish-Blade",
        "{2}{W}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .with_ability(self_static(
        delirium(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(self_static(
        delirium(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
}
