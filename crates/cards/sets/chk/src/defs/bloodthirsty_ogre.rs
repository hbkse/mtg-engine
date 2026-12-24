use crate::helpers::*;
use crate::ids::BLOODTHIRSTY_OGRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::ActivatedAbility;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Bloodthirsty Ogre: {T}: Put a devotion counter on this creature.
// {T}: Target creature gets -X/-X until end of turn, where X is the number of devotion counters on this creature. Activate only if you control a Demon.
pub fn card() -> CardDefinition {
    let x = || {
        Amount::Scaled(
            Box::new(Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(named("devotion")),
            }),
            -1,
        )
    };
    CardDefinition::creature(BLOODTHIRSTY_OGRE, "Bloodthirsty Ogre", "{2}{B}", &["Ogre", "Warrior", "Shaman"], 3, 1)
.with_ability(Ability::activated(vec![Cost::Tap], vec![], put_counters(Objects::This, named("devotion"), 1)).with_text("{T}: Put a devotion counter on this creature."))
.with_ability(Ability::Activated(ActivatedAbility { condition: Some(one_exists(ObjectFilter::permanent().subtype("Demon").you_control())), ..ActivatedAbility::new(vec![Cost::Tap], vec![TargetSpec::creature()], Effect::Pump { what: Objects::Target(0), power: x(), toughness: x() }) }).with_text("{T}: Target creature gets -X/-X until end of turn, where X is the number of devotion counters on this creature. Activate only if you control a Demon."))
}
