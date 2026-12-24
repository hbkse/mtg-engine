use crate::ids::BRIAR_SHIELD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Briar Shield: Enchant creature
// Enchanted creature gets +1/+1.
// Sacrifice this Aura: Enchanted creature gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BRIAR_SHIELD,
        "Briar Shield",
        "{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::pump(Objects::Attached, 3, 3),
        )
        .with_text("Sacrifice this Aura: Enchanted creature gets +3/+3 until end of turn."),
    )
}
