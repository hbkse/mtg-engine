use crate::ids::CAPTAINS_TUTELAGE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Captain's Tutelage: Flash
// Enchant creature
// When this Aura enters, enchanted creature gains first strike until end of turn.
// Enchanted creature gets +2/+0.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CAPTAINS_TUTELAGE,
        "Captain's Tutelage",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::gain_keyword(Objects::Attached, Keyword::FirstStrike),
        )
        .with_text(
            "When this Aura enters, enchanted creature gains first strike until end of turn.",
        ),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
}
