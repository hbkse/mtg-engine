use crate::helpers::*;
use crate::ids::RUNECHANTERS_PIKE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Runechanter's Pike: Equipped creature has first strike and gets +X/+0, where X is the number of instant and sorcery cards in your graveyard.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(RUNECHANTERS_PIKE, "Runechanter's Pike", "{2}", "{2}")
        .with_ability(Ability::grant(
            ObjectFilter::attached(),
            Keyword::FirstStrike,
        ))
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: count(instant_or_sorcery_in_your_graveyard()),
            toughness: Amount::Fixed(0),
        }))
}
