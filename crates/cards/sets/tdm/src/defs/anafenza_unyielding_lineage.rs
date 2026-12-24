use crate::helpers::*;
use crate::ids::ANAFENZA_UNYIELDING_LINEAGE;
use mtg_engine_core::ability::Keyword::{FirstStrike, Flash};
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Anafenza, Unyielding Lineage: Flash
// First strike
// Whenever another nontoken creature you control dies, Anafenza endures 2. (Put two +1/+1 counters on it or create a 2/2 white Spirit creature token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANAFENZA_UNYIELDING_LINEAGE,
        "Anafenza, Unyielding Lineage",
        "{2}{W}",
        &["Spirit", "Soldier"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Flash, FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other().token(false)),
            vec![],
            Effect::endure(Objects::This, Amount::Fixed(2)),
        )
        .with_text("Whenever another nontoken creature you control dies, Anafenza endures 2."),
    )
}
