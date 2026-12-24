use crate::helpers::*;
use crate::ids::RECKLESS_CHARGE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Reckless Charge: Target creature gets +3/+0 and gains haste until end of turn.
// Flashback {2}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RECKLESS_CHARGE, "Reckless Charge", "{R}")
        .spell(
            vec![TargetSpec::creature()],
            pump_and_grant(0, 3, 0, Keyword::Haste),
        )
        .with_ability(Ability::flashback("{2}{R}"))
}
