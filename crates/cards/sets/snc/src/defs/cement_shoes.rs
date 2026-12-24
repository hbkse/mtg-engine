use crate::ids::CEMENT_SHOES;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cement Shoes: Equipped creature gets +3/+3 and has "At the beginning of your end step, tap this creature."
// Equipped creature doesn't untap during its controller's untap step.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(CEMENT_SHOES, "Cement Shoes", "{1}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(Trigger::your_end_step(), vec![], Effect::Tap(Objects::This))
                    .with_text("At the beginning of your end step, tap this creature."),
            ),
        }))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::DoesntUntap,
        }))
}
