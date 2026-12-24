use crate::helpers::*;
use crate::ids::NURTURING_LICID;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Nurturing Licid: {G}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it to target creature. You may pay {G} to end this effect.
// {G}: Regenerate enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NURTURING_LICID,
        "Nurturing Licid",
        "{1}{G}",
        &["Licid"],
        1,
        1,
    )
    .with_ability(licid("{G}", "{G}"))
    .with_ability(
        Ability::activated(
            vec![mana("{G}")],
            vec![],
            Effect::regenerate(Objects::Attached),
        )
        .with_text("{G}: Regenerate enchanted creature."),
    )
}
