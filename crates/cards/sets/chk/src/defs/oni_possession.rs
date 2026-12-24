use crate::helpers::*;
use crate::ids::ONI_POSSESSION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Oni Possession: Enchant creature
// At the beginning of your upkeep, sacrifice a creature.
// Enchanted creature gets +3/+3 and has trample.
// Enchanted creature is a Demon Spirit.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ONI_POSSESSION,
        "Oni Possession",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of your upkeep, sacrifice a creature."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            set_subtypes: Some(strings(&["Demon", "Spirit"])),
            ..Default::default()
        },
    }))
}
