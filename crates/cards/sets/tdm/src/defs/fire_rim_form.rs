use crate::ids::FIRE_RIM_FORM;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Fire-Rim Form: Flash
// Enchant creature
// When this Aura enters, enchanted creature gains first strike until end of turn.
// Enchanted creature gets +2/+0.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FIRE_RIM_FORM,
        "Fire-Rim Form",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::when_enters(Effect::gain_keyword(Objects::Attached, FirstStrike)).with_text(
            "When this Aura enters, enchanted creature gains first strike until end of turn.",
        ),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
}
