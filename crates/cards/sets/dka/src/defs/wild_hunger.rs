use crate::helpers::*;
use crate::ids::WILD_HUNGER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Wild Hunger: Target creature gets +3/+1 and gains trample until end of turn.
// Flashback {3}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(WILD_HUNGER, "Wild Hunger", "{2}{G}")
        .with_ability(Ability::flashback("{3}{R}"))
        .spell(
            vec![TargetSpec::creature()],
            pump_and_grant(0, 3, 1, Keyword::Trample),
        )
}
