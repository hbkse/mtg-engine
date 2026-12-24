use crate::helpers::*;
use crate::ids::VAMPIRES_KISS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Vampire's Kiss: Target player loses 2 life and you gain 2 life. Create two Blood tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VAMPIRES_KISS, "Vampire's Kiss", "{1}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            lose(2, PlayerRef::Target(0)),
            Effect::gain_life(2),
            create_blood(Amount::Fixed(2)),
        ]),
    )
}
