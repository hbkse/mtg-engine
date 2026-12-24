use crate::helpers::*;
use crate::ids::DROVER_OF_THE_MIGHTY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Drover of the Mighty: This creature gets +2/+2 as long as you control a Dinosaur.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DROVER_OF_THE_MIGHTY,
        "Drover of the Mighty",
        "{1}{G}",
        &["Human", "Druid"],
        1,
        1,
    )
    .with_ability(self_static(
        you_control_one(ObjectFilter::permanent().subtype("Dinosaur").you_control()),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
    .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
