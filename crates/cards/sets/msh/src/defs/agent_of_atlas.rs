use crate::ids::AGENT_OF_ATLAS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Agent of Atlas: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AGENT_OF_ATLAS,
        "Agent of Atlas",
        "{1}{W}",
        &["Human", "Spy", "Hero"],
        2,
        2,
    )
    .with_ability(Ability::prowess())
}
