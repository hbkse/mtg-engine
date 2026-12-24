use crate::ids::ASPECT_OF_MANTICORE;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{FirstStrike, Flash},
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Aspect of Manticore: Flash
// Enchant creature
// When this Aura enters, enchanted creature gains first strike until end of turn.
// Enchanted creature gets +2/+0.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ASPECT_OF_MANTICORE,
        "Aspect of Manticore",
        "{2}{R}",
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
