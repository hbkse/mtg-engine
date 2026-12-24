use crate::ids::BRAMBLE_ARMOR;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bramble Armor: When this Equipment enters, attach it to target creature you control.
// Equipped creature gets +2/+1.
// Equip {4}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BRAMBLE_ARMOR, "Bramble Armor", "{1}{G}", "{4}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("When this Equipment enters, attach it to target creature you control."),
        )
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(1),
        }))
}
