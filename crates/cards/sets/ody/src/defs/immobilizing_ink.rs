use crate::helpers::*;
use crate::ids::IMMOBILIZING_INK;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Immobilizing Ink: Enchant creature
// Enchanted creature doesn't untap during its controller's untap step.
// Enchanted creature has "{1}, Discard a card: Untap this creature."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        IMMOBILIZING_INK,
        "Immobilizing Ink",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(attached_has(
        Ability::activated(
            vec![mana("{1}"), Cost::DiscardCard],
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("{1}, Discard a card: Untap this creature."),
    ))
}
