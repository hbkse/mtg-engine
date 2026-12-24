use crate::ids::IMPS_TAUNT;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Imps' Taunt: Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Target creature attacks this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::instant(IMPS_TAUNT, "Imps' Taunt", "{1}{B}")
        .with_ability(Ability::buyback("{3}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::attacks_this_turn_if_able()),
        )
}
