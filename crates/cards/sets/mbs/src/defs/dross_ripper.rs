use crate::helpers::*;
use crate::ids::DROSS_RIPPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Dross Ripper: {2}{B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DROSS_RIPPER,
        "Dross Ripper",
        "{4}",
        &["Phyrexian", "Dog"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(vec![mana("{2}{B}")], vec![], Effect::pump_self(1, 1))
            .with_text("{2}{B}: This creature gets +1/+1 until end of turn."),
    )
}
