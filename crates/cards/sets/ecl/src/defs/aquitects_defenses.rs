use crate::helpers::*;
use crate::ids::AQUITECTS_DEFENSES;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Aquitect's Defenses: Flash
// Enchant creature you control
// When this Aura enters, enchanted creature gains hexproof until end of turn. (It can't be the target of spells or abilities your opponents control.)
// Enchanted creature gets +1/+2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        AQUITECTS_DEFENSES,
        "Aquitect's Defenses",
        "{1}{U}",
        creatures_you_control(),
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::when_enters(Effect::gain_keyword(Objects::Attached, Hexproof)).with_text(
            "When this Aura enters, enchanted creature gains hexproof until end of turn.",
        ),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
}
