use crate::ids::RIVEN_TURNBULL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Riven Turnbull: {T}: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIVEN_TURNBULL,
        "Riven Turnbull",
        "{5}{U}{B}",
        &["Human", "Advisor"],
        5,
        7,
    )
    .legendary()
    .with_ability(Ability::tap_for_mana(ManaType::Black))
}
