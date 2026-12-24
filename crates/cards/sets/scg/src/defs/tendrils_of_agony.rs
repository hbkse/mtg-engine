use crate::helpers::*;
use crate::ids::TENDRILS_OF_AGONY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tendrils of Agony: Target player loses 2 life and you gain 2 life.
// Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TENDRILS_OF_AGONY, "Tendrils of Agony", "{2}{B}{B}")
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![lose(2, PlayerRef::Target(0)), Effect::gain_life(2)]),
        )
        .with_ability(Ability::storm())
}
