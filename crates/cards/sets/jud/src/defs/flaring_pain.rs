use crate::ids::FLARING_PAIN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Flaring Pain: Damage can't be prevented this turn.
// Flashback {R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLARING_PAIN, "Flaring Pain", "{1}{R}")
        .spell(
            vec![],
            Effect::this_turn_only(StaticAbility::damage_cant_be_prevented()),
        )
        .with_ability(Ability::flashback("{R}"))
}
