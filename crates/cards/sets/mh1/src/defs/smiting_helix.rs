use crate::ids::SMITING_HELIX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Smiting Helix: Smiting Helix deals 3 damage to any target and you gain 3 life.
// Flashback {R}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SMITING_HELIX, "Smiting Helix", "{3}{B}")
        .spell(
            vec![TargetSpec::any_target()],
            Effect::seq(vec![Effect::damage(3, 0), Effect::gain_life(3)]),
        )
        .with_ability(Ability::flashback("{R}{W}"))
}
