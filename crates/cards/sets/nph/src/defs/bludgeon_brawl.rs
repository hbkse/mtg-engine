use crate::helpers::*;
use crate::ids::BLUDGEON_BRAWL;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bludgeon Brawl: Each noncreature, non-Equipment artifact is an Equipment with equip {X} and "Equipped creature gets +X/+0," where X is that artifact's mana value.
pub fn card() -> CardDefinition {
    // X is the artifact's own mana value (rule 107.3c: defined by the text,
    // not chosen).
    let value = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::ManaValue,
    };
    let equip = Ability::EquipWith(ActivatedAbility {
        sorcery_speed: true,
        x_is: Some(value()),
        text: Some("Equip {X}".to_string()),
        ..ActivatedAbility::new(
            vec![Cost::Mana(cost("{X}"))],
            vec![TargetSpec::creature().you_control()],
            Effect::Attach {
                what: Objects::This,
                to: Objects::Target(0),
            },
        )
    });
    let pump = Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: value(),
        toughness: Amount::Fixed(0),
    });
    CardDefinition::enchantment(BLUDGEON_BRAWL, "Bludgeon Brawl", "{2}{R}").with_ability(
        Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .not_type(CardType::Creature)
                .except(ObjectFilter::permanent().subtype("Equipment")),
            changes: CharacteristicChanges {
                add_subtypes: vec!["Equipment".into()],
                add_abilities: vec![equip, pump],
                ..Default::default()
            },
        }),
    )
}
