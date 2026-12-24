use crate::ids::FIRES_OF_UNDEATH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Fires of Undeath: Fires of Undeath deals 2 damage to any target.
// Flashback {5}{B} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FIRES_OF_UNDEATH, "Fires of Undeath", "{2}{R}")
        .with_ability(Ability::flashback("{5}{B}"))
        .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0))
}
