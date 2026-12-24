use crate::helpers::*;
use crate::ids::SERPENT_SKIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Serpent Skin: Flash
// Enchant creature
// Enchanted creature gets +1/+1.
// {G}: Regenerate enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SERPENT_SKIN,
        "Serpent Skin",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(
        Ability::activated(
            vec![mana("{G}")],
            vec![],
            Effect::regenerate(Objects::Attached),
        )
        .with_text("{G}: Regenerate enchanted creature."),
    )
}
