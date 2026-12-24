use crate::helpers::*;
use crate::ids::SQUIRES_DEVOTION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Squire's Devotion: Enchant creature
// Enchanted creature gets +1/+1 and has lifelink.
// When this Aura enters, create a 1/1 white Vampire creature token with lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SQUIRES_DEVOTION,
        "Squire's Devotion",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Lifelink))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("rix", token_ids::VAMPIRE_1_1_WHITE), 1),
        )
        .with_text(
            "When this Aura enters, create a 1/1 white Vampire creature token with lifelink.",
        ),
    )
}
