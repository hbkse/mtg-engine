use crate::helpers::*;
use crate::ids::RINGING_STRIKE_MASTERY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ringing Strike Mastery: Enchant creature
// When this Aura enters, tap enchanted creature.
// Enchanted creature doesn't untap during its controller's untap step.
// Enchanted creature has "{5}: Untap this creature."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        RINGING_STRIKE_MASTERY,
        "Ringing Strike Mastery",
        "{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::Tap(Objects::Attached),
        )
        .with_text("When this Aura enters, tap enchanted creature."),
    )
    // Rule 502.3.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(vec![mana("{5}")], vec![], Effect::Untap(Objects::This))
                .with_text("{5}: Untap this creature."),
        ),
    }))
}
