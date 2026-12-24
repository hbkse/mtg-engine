use crate::helpers::*;
use crate::ids::BROADCAST_RAMBLER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Broadcast Rambler: When this Vehicle enters, create a 1/1 colorless Thopter artifact creature token with flying.
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BROADCAST_RAMBLER, "Broadcast Rambler", "{4}{W}")
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 4)
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("dft", token_ids::THOPTER_1_1_COLORLESS), 1))
                .with_text("When this Vehicle enters, create a 1/1 colorless Thopter artifact creature token with flying."),
        )
        .with_ability(Ability::crew(1))
}
