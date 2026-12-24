use crate::helpers::*;
use crate::ids::FAEBURROW_ELDER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Faeburrow Elder: Vigilance
// This creature gets +1/+1 for each color among permanents you control.
// {T}: For each color among permanents you control, add one mana of that color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAEBURROW_ELDER,
        "Faeburrow Elder",
        "{1}{G}{W}",
        &["Treefolk", "Druid"],
        0,
        0,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: vivid(),
        toughness: vivid(),
    }))
    .with_ability(tap_mana_ability(Effect::produce(
        ManaProduce::EachColorAmong(ObjectFilter::permanent().you_control()),
    )))
}
