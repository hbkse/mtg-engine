use crate::helpers::*;
use crate::ids::ALMS_OF_THE_VEIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Alms of the Vein: Target opponent loses 3 life and you gain 3 life.
// Madness {B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ALMS_OF_THE_VEIN, "Alms of the Vein", "{2}{B}")
        .spell(
            vec![TargetSpec::opponent()],
            Effect::seq(vec![lose(3, PlayerRef::Target(0)), Effect::gain_life(3)]),
        )
        .with_ability(Ability::madness("{B}"))
}
