use crate::helpers::*;
use crate::ids::SHACKLES;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Shackles: Enchant creature
// Enchanted creature doesn't untap during its controller's untap step.
// {W}: Return this Aura to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(SHACKLES, "Shackles", "{2}{W}", ObjectFilter::creature())
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{W}")],
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("{W}: Return this Aura to its owner's hand."),
        )
}
