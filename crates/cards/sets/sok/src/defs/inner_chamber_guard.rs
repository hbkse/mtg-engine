use crate::ids::INNER_CHAMBER_GUARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Inner-Chamber Guard: Bushido 2 (Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INNER_CHAMBER_GUARD,
        "Inner-Chamber Guard",
        "{1}{W}",
        &["Human", "Samurai"],
        0,
        2,
    )
    .with_ability(Ability::bushido(2))
}
