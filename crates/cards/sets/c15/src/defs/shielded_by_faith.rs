use crate::ids::SHIELDED_BY_FAITH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Shielded by Faith: Enchant creature
// Enchanted creature has indestructible.
// Whenever a creature enters, you may attach this Aura to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SHIELDED_BY_FAITH,
        "Shielded by Faith",
        "{1}{W}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(
        ObjectFilter::attached(),
        Keyword::Indestructible,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Attach {
                    what: Objects::This,
                    to: Objects::Triggering,
                }),
            },
        )
        .with_text("Whenever a creature enters, you may attach this Aura to that creature."),
    )
}
