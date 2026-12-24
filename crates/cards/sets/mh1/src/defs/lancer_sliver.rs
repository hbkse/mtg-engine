use crate::helpers::*;
use crate::ids::LANCER_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Lancer Sliver: Sliver creatures you control have first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LANCER_SLIVER, "Lancer Sliver", "{2}{W}", &["Sliver"], 2, 2)
        .with_ability(Ability::grant(
            creatures_you_control().subtype("Sliver"),
            Keyword::FirstStrike,
        ))
}
