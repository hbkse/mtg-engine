use crate::ids::COURT_OF_CUNNING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Court of Cunning: When this enchantment enters, you become the monarch.
// At the beginning of your upkeep, any number of target players each mill two cards. If you're the monarch, each of those players mills ten cards instead. (To mill a card, a player puts the top card of their library into their graveyard.)
pub fn card() -> CardDefinition {
    let mill = |n: i32| Effect::Mill {
        player: PlayerRef::EachTargetPlayer,
        count: Amount::Fixed(n),
    };
    CardDefinition::enchantment(COURT_OF_CUNNING, "Court of Cunning", "{1}{U}{U}")
        .with_ability(
            Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
                .with_text("When this enchantment enters, you become the monarch."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![TargetSpec::player().any_number()],
                // "Instead" is settled as the ability resolves.
                Effect::if_else(Condition::you_are_the_monarch(), mill(10), mill(2)),
            )
            .with_text("At the beginning of your upkeep, any number of target players each mill two cards. If you're the monarch, each of those players mills ten cards instead."),
        )
}
