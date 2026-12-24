use crate::ids::DEMONIC_PACT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Demonic Pact: At the beginning of your upkeep, choose one that hasn't been chosen — This enchantment deals 4 damage to any target and you gain 4 life; or target opponent discards two cards; or draw two cards; or you lose the game.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DEMONIC_PACT, "Demonic Pact", "{2}{B}{B}").with_ability(
        Ability::triggered_modal(
            Trigger::your_upkeep(),
            None,
            vec![
                (
                    vec![TargetSpec::any_target()],
                    Effect::seq(vec![Effect::damage(4, 0), Effect::gain_life(4)]),
                ),
                (
                    vec![TargetSpec::opponent()],
                    Effect::Discard {
                        player: PlayerRef::Target(0),
                        count: Some(mtg_engine_core::effect::Amount::Fixed(2)),
                    },
                ),
                (vec![], Effect::draw(2)),
                (
                    vec![],
                    Effect::LoseGame {
                        player: PlayerRef::Controller,
                    },
                ),
            ],
            true,
        ).with_text("At the beginning of your upkeep, choose one that hasn't been chosen —\n• This enchantment deals 4 damage to any target and you gain 4 life.\n• Target opponent discards two cards.\n• Draw two cards.\n• You lose the game.")
    )
}
