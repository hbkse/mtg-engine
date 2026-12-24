use crate::helpers::*;
use crate::ids::THORNBITE_STAFF;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thornbite Staff: Equipped creature has "{2}, {T}: This creature deals 1 damage to any target" and "Whenever a creature dies, untap this creature."
// Whenever a Shaman creature enters, you may attach this Equipment to it.
// Equip {4}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(THORNBITE_STAFF, "Thornbite Staff", "{2}", "{4}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Shaman", "Equipment"])
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![mana("{2}"), Cost::Tap],
                    vec![TargetSpec::any_target()],
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Fixed(1),
                    },
                )
                .with_text("{2}, {T}: This creature deals 1 damage to any target"),
            ),
        }))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::dies(ObjectFilter::creature()),
                    vec![],
                    Effect::Untap(Objects::This),
                )
                .with_text("Whenever a creature dies, untap this creature."),
            ),
        }))
        .with_ability(attach_on_enters("Shaman"))
}
