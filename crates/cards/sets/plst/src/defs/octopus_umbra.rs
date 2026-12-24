use crate::helpers::*;
use crate::ids::OCTOPUS_UMBRA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Octopus Umbra: Enchant creature
// Enchanted creature has base power and toughness 8/8 and has "Whenever this creature attacks, you may tap target creature with power 8 or less."
// Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it and destroy this Aura.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(OCTOPUS_UMBRA, "Octopus Umbra", "{3}{U}{U}", ObjectFilter::creature())
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached(),
            changes: CharacteristicChanges {
                set_base_pt: Some((8, 8)),
                add_abilities: vec![
                    Ability::triggered(
                        Trigger::this_attacks(),
                        vec![TargetSpec::object(ObjectFilter::creature().max_power(8))],
                        Effect::Optional {
                            effect: Box::new(Effect::Tap(Objects::Target(0))),
                        },
                    )
                    .with_text("Whenever this creature attacks, you may tap target creature with power 8 or less."),
                ],
                ..Default::default()
            },
        }))
        .with_ability(Ability::umbra_armor())
}
