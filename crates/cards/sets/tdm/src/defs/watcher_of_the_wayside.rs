use crate::ids::WATCHER_OF_THE_WAYSIDE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Watcher of the Wayside: When this creature enters, target player mills two cards. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WATCHER_OF_THE_WAYSIDE,
        "Watcher of the Wayside",
        "{3}",
        &["Golem"],
        3,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(2),
                },
                Effect::gain_life(2),
            ]),
        )
        .with_text("When this creature enters, target player mills two cards. You gain 2 life."),
    )
}
