use crate::ids::SUPER_SPEED;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Super Speed: Flash
// Enchant creature
// When this Aura enters, enchanted creature gains first strike until end of turn.
// Enchanted creature gets +1/+0 and has haste.
pub fn card() -> CardDefinition {
    CardDefinition::aura(SUPER_SPEED, "Super Speed", "{R}", ObjectFilter::creature())
        .with_keywords(&[Flash])
        .with_ability(
            Ability::when_enters(Effect::gain_keyword(Objects::Attached, FirstStrike)).with_text(
                "When this Aura enters, enchanted creature gains first strike until end of turn.",
            ),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Haste))
}
