use crate::ids::NEZUMI_RONIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Nezumi Ronin: Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEZUMI_RONIN,
        "Nezumi Ronin",
        "{2}{B}",
        &["Rat", "Samurai"],
        3,
        1,
    )
    .with_ability(Ability::bushido(1))
}
