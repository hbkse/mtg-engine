use crate::ids::COILS_OF_THE_MEDUSA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Coils of the Medusa: Enchant creature
// Enchanted creature gets +1/-1.
// Sacrifice this Aura: Destroy all non-Wall creatures blocking enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        COILS_OF_THE_MEDUSA,
        "Coils of the Medusa",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, -1))
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature()
                    .not_subtype("Wall")
                    .blocking(ObjectFilter::creature().among(Objects::Attached)),
            )),
        )
        .with_text(
            "Sacrifice this Aura: Destroy all non-Wall creatures blocking enchanted creature.",
        ),
    )
}
