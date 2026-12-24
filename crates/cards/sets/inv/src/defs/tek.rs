use crate::helpers::*;
use crate::ids::TEK;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Tek: This creature gets +0/+2 as long as you control a Plains, has flying as long as you control an Island, gets +2/+0 as long as you control a Swamp, has first strike as long as you control a Mountain, and has trample as long as you control a Forest.
pub fn card() -> CardDefinition {
    let has = |land: &str| -> Condition {
        you_control_one(ObjectFilter::permanent().subtype(land).you_control())
    };
    let stats = |power, toughness| StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: Amount::Fixed(power),
        toughness: Amount::Fixed(toughness),
    };
    let keyword = |k| StaticAbility::GrantAbility {
        filter: ObjectFilter::attached_self(),
        ability: Box::new(Ability::Keyword(k)),
    };
    CardDefinition::creature(TEK, "Tek", "{5}", &["Dragon"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(Ability::as_long_as(has("Plains"), stats(0, 2)))
        .with_ability(Ability::as_long_as(has("Island"), keyword(Keyword::Flying)))
        .with_ability(Ability::as_long_as(has("Swamp"), stats(2, 0)))
        .with_ability(Ability::as_long_as(
            has("Mountain"),
            keyword(Keyword::FirstStrike),
        ))
        .with_ability(Ability::as_long_as(
            has("Forest"),
            keyword(Keyword::Trample),
        ))
}
