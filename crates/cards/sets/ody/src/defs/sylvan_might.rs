use crate::helpers::*;
use crate::ids::SYLVAN_MIGHT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Sylvan Might: Target creature gets +2/+2 and gains trample until end of turn.
// Flashback {2}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SYLVAN_MIGHT, "Sylvan Might", "{1}{G}")
        .spell(
            vec![TargetSpec::creature()],
            pump_and_grant(0, 2, 2, Keyword::Trample),
        )
        .with_ability(Ability::flashback("{2}{G}{G}"))
}
