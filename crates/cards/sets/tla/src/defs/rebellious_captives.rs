use crate::helpers::*;
use crate::ids::REBELLIOUS_CAPTIVES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Rebellious Captives: Exhaust — {6}: Put two +1/+1 counters on this creature, then earthbend 2. (Target land you control becomes a 0/0 creature with haste that's still a land. Put two +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped. Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REBELLIOUS_CAPTIVES,
        "Rebellious Captives",
        "{1}{G}",
        &["Human", "Peasant", "Ally"],
        2,
        2,
    )
    .with_ability(
        Ability::exhaust(
            vec![mana("{6}")],
            vec![land_you_control()],
            Effect::seq(vec![plus_one(Objects::This, 2), Effect::earthbend(0, 2)]),
            false,
        )
        .with_text("Exhaust — {6}: Put two +1/+1 counters on this creature, then earthbend 2."),
    )
}
