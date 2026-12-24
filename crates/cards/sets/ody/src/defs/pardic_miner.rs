use crate::ids::PARDIC_MINER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Pardic Miner: Sacrifice this creature: Target player can't play lands this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PARDIC_MINER, "Pardic Miner", "{1}{R}", &["Dwarf"], 1, 1).with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::player()],
            Effect::player_gets(
                PlayerRef::Target(0),
                StaticAbility::cant_play_lands(Who::You),
            ),
        )
        .with_text("Sacrifice this creature: Target player can't play lands this turn."),
    )
}
