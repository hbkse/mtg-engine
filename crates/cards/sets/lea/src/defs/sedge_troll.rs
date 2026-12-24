use crate::helpers::*;
use crate::ids::SEDGE_TROLL;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sedge Troll: This creature gets +1/+1 as long as you control a Swamp.
// {B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SEDGE_TROLL, "Sedge Troll", "{2}{R}", &["Troll"], 2, 2)
        .with_ability(self_static(
            control_at_least(ObjectFilter::permanent().subtype("Swamp"), 1),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        ))
        .with_ability(
            Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{B}: Regenerate this creature."),
        )
}
