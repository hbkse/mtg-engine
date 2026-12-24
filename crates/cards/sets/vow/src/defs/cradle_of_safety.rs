use crate::ids::CRADLE_OF_SAFETY;
use mtg_engine_core::ability::{Ability, Keyword::Flash};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cradle of Safety: Flash
// Enchant creature you control
// When this Aura enters, enchanted creature gains hexproof until end of turn.
// Enchanted creature gets +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CRADLE_OF_SAFETY,
        "Cradle of Safety",
        "{1}{U}",
        ObjectFilter::creature().you_control(),
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::when_enters(Effect::gain_keyword(
            Objects::Attached,
            mtg_engine_core::ability::Keyword::Hexproof,
        ))
        .with_text("When this Aura enters, enchanted creature gains hexproof until end of turn."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
}
