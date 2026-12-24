use crate::ids::BLACK_CAT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Black Cat: When this creature dies, target opponent discards a card at random.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLACK_CAT, "Black Cat", "{1}{B}", &["Zombie", "Cat"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![TargetSpec::opponent()],
                Effect::DiscardAtRandom {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("When this creature dies, target opponent discards a card at random."),
        )
}
