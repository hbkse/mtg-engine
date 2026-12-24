use crate::helpers::*;
use crate::ids::MORKRUT_BEHEMOTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Morkrut Behemoth: As an additional cost to cast this spell, sacrifice a creature or pay {1}{B}.
// Menace
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MORKRUT_BEHEMOTH,
        "Morkrut Behemoth",
        "{4}{B}",
        &["Zombie", "Giant"],
        7,
        6,
    )
    .with_ability(Ability::AdditionalCost(Cost::SacrificeOrPay {
        filter: creatures_you_control(),
        mana: cost("{1}{B}"),
    }))
    .with_keywords(&[Keyword::Menace])
}
