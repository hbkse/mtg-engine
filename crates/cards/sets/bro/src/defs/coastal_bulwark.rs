use crate::helpers::*;
use crate::ids::COASTAL_BULWARK;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Defender, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Coastal Bulwark: Defender
// This creature gets +2/+0 as long as you control an Island.
// {2}, {T}: Surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(COASTAL_BULWARK, "Coastal Bulwark", "{2}", &["Wall"], 1, 3)
        .also_type(CardType::Artifact)
        .with_keywords(&[Defender])
        .with_ability(Ability::as_long_as(
            you_control_one(ObjectFilter::permanent().subtype("Island").you_control()),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        ))
        .with_ability(
            Ability::activated(vec![mana("{2}"), Cost::Tap], vec![], Effect::surveil(1))
                .with_text("{2}, {T}: Surveil 1."),
        )
}
