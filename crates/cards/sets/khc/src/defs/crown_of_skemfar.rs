use crate::helpers::*;
use crate::ids::CROWN_OF_SKEMFAR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Crown of Skemfar: Enchant creature
// Enchanted creature gets +1/+1 for each Elf you control and has reach.
// {2}{G}: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    let elves = || count(ObjectFilter::permanent().subtype("Elf").you_control());
    CardDefinition::aura(
        CROWN_OF_SKEMFAR,
        "Crown of Skemfar",
        "{2}{G}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: elves(),
        toughness: elves(),
    }))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Reach))
    .with_ability(graveyard_ability(
        vec![mana("{2}{G}")],
        Effect::ReturnToHand(Objects::This),
        None,
        "{2}{G}: Return this card from your graveyard to your hand.",
    ))
}
