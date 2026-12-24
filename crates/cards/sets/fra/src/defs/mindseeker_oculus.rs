use crate::ids::MINDSEEKER_OCULUS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mindseeker Oculus: When this creature enters, empower Jace 4. (Put four loyalty counters on a Jace token you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINDSEEKER_OCULUS,
        "Mindseeker Oculus",
        "{2}{U}",
        &["Homunculus"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::empower_jace(4))
            .with_text("When this creature enters, empower Jace 4."),
    )
}
