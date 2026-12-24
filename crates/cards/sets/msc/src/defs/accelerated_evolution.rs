use crate::helpers::*;
use crate::ids::ACCELERATED_EVOLUTION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Accelerated Evolution: Flash
// Enchant creature you control
// When this Aura enters, enchanted creature gains hexproof until end of turn. (It can't be the target of spells or abilities your opponents control.)
// Enchanted creature gets +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ACCELERATED_EVOLUTION,
        "Accelerated Evolution",
        "{2}{G}",
        creatures_you_control(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::when_enters(Effect::gain_keyword(Objects::Attached, Keyword::Hexproof)).with_text(
            "When this Aura enters, enchanted creature gains hexproof until end of turn.",
        ),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
}
