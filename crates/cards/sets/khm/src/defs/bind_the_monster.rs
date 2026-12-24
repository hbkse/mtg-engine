use crate::ids::BIND_THE_MONSTER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Bind the Monster: Enchant creature
// When this Aura enters, tap enchanted creature. It deals damage to you equal to its power.
// Enchanted creature doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BIND_THE_MONSTER,
        "Bind the Monster",
        "{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Tap(Objects::Attached),
            Effect::DealDamage {
                from: Objects::Attached,
                to: DamageTo::Players(PlayerRef::Controller),
                amount: Amount::Quantity {
                    of: Objects::Attached,
                    what: Quantity::Power,
                },
            },
        ]))
        .with_text("When this Aura enters, tap enchanted creature. It deals damage to you equal to its power."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
}
