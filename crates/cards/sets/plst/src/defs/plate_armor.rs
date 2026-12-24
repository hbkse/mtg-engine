use crate::helpers::*;
use crate::ids::PLATE_ARMOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Plate Armor: Equipped creature gets +3/+3 and has ward {1}. (Whenever equipped creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)
// Equip {3}. This ability costs {1} less to activate for each other Equipment you control. ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    let equip = Ability::EquipWith(ActivatedAbility {
        sorcery_speed: true,
        costs_less: Some(count(
            ObjectFilter::permanent()
                .subtype("Equipment")
                .you_control()
                .other(),
        )),
        text: Some(
            "Equip {3}. This ability costs {1} less to activate for each other Equipment you control."
                .into(),
        ),
        ..ActivatedAbility::new(
            vec![mana("{3}")],
            vec![TargetSpec::creature().you_control()],
            Effect::Attach {
                what: Objects::This,
                to: Objects::Target(0),
            },
        )
    });
    CardDefinition::artifact(PLATE_ARMOR, "Plate Armor", "{2}{W}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::ward("{1}", 0)),
        }))
        .with_ability(equip)
}
