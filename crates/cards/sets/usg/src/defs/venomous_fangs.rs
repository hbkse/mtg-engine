use crate::ids::VENOMOUS_FANGS;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Venomous Fangs: Enchant creature
// Whenever enchanted creature deals damage to a creature, destroy the other creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        VENOMOUS_FANGS,
        "Venomous Fangs",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(ObjectFilter::attached(), None, DamageRecipient::Creature),
            vec![],
            // "The other creature": none if it damaged itself.
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent()
                    .among(Objects::Triggering)
                    .except(ObjectFilter::attached()),
            )),
        )
        .with_text(
            "Whenever enchanted creature deals damage to a creature, destroy the other creature.",
        ),
    )
}
