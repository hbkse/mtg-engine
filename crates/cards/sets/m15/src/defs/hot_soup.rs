use crate::ids::HOT_SOUP;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Hot Soup: Equipped creature can't be blocked.
// Whenever equipped creature is dealt damage, destroy it.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HOT_SOUP, "Hot Soup", "{1}", "{3}")
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBeBlocked,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::dealt_damage(ObjectFilter::attached()),
                vec![],
                // "It" is the creature dealt damage, even if the Equipment has moved
                // since.
                Effect::Destroy(Objects::Triggering),
            )
            .with_text("Whenever equipped creature is dealt damage, destroy it."),
        )
}
