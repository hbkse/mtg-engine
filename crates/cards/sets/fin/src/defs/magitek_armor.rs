use crate::helpers::*;
use crate::ids::MAGITEK_ARMOR;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Magitek Armor: When this Vehicle enters, create a 1/1 colorless Hero creature token.
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MAGITEK_ARMOR, "Magitek Armor", "{3}{W}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("fin", token_ids::HERO_1_1_COLORLESS),
                1,
            ))
            .with_text("When this Vehicle enters, create a 1/1 colorless Hero creature token."),
        )
        .with_ability(Ability::crew(1))
}
