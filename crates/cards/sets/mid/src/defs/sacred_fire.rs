use crate::ids::SACRED_FIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Sacred Fire: Sacred Fire deals 2 damage to any target and you gain 2 life.
// Flashback {4}{R}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SACRED_FIRE, "Sacred Fire", "{R}{W}")
        .with_ability(Ability::flashback("{4}{R}{W}"))
        .spell(
            vec![TargetSpec::any_target()],
            Effect::seq(vec![Effect::damage(2, 0), Effect::gain_life(2)]),
        )
}
