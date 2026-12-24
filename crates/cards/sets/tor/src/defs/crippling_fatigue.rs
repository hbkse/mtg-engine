use crate::ids::CRIPPLING_FATIGUE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Crippling Fatigue: Target creature gets -2/-2 until end of turn.
// Flashback—{1}{B}, Pay 3 life. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRIPPLING_FATIGUE, "Crippling Fatigue", "{1}{B}{B}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -2, -2))
        .with_ability(Ability::flashback("{1}{B}"))
        .with_ability(Ability::FlashbackAdditionalCost(Cost::PayLife(3)))
}
