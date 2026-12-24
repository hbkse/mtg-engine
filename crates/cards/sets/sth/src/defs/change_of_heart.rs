use crate::ids::CHANGE_OF_HEART;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Change of Heart: Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Target creature can't attack this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHANGE_OF_HEART, "Change of Heart", "{W}")
        .with_ability(Ability::buyback("{3}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantAttack),
        )
}
