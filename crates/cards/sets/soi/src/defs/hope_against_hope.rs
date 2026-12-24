use crate::helpers::*;
use crate::ids::HOPE_AGAINST_HOPE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Hope Against Hope: Enchant creature
// Enchanted creature gets +1/+1 for each creature you control.
// As long as enchanted creature is a Human, it has first strike.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        HOPE_AGAINST_HOPE,
        "Hope Against Hope",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: count(creatures_you_control()),
        toughness: count(creatures_you_control()),
    }))
    .with_ability(Ability::grant(
        ObjectFilter::attached().subtype("Human"),
        Keyword::FirstStrike,
    ))
}
