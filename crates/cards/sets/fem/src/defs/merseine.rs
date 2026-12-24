use crate::helpers::*;
use crate::ids::MERSEINE;
use mtg_engine_core::ability::{Ability, Activator, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Merseine: Enchant creature
// This Aura enters with three net counters on it.
// Enchanted creature doesn't untap during its controller's untap step if this Aura has a net counter on it.
// Pay enchanted creature's mana cost: Remove a net counter from this Aura. Only the controller of the enchanted creature may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::aura(MERSEINE, "Merseine", "{2}{U}{U}", ObjectFilter::creature())
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("net"),
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(Ability::as_long_as(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().with_counter(named("net")),
            },
            StaticAbility::Restriction {
                filter: ObjectFilter::attached(),
                restriction: Restriction::DoesntUntap,
            },
        ))
        .with_ability(
            Ability::activated(
                vec![Cost::ManaCostOf(Objects::Attached)],
                vec![],
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: named("net"),
                    count: Amount::Fixed(1),
                },
            )
            .activated_by(Activator::Player(PlayerRef::ControllerOfAttached))
            .with_text("Pay enchanted creature's mana cost: Remove a net counter from this Aura. Only the controller of the enchanted creature may activate this ability."),
        )
}
