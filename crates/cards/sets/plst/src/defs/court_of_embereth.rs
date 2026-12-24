use crate::helpers::*;
use crate::ids::COURT_OF_EMBERETH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;

pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COURT_OF_EMBERETH, "Court of Embereth", "{2}{R}{R}")
        .with_ability(
            Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
                .with_text("When this enchantment enters, you become the monarch."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(
                        tokens::creature("Knight", &[Color::Red], &["Knight"], 3, 1),
                        1,
                    ),
                    Effect::when(
                        Condition::you_are_the_monarch(),
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Players(PlayerRef::EachOpponent),
                            amount: count(creatures_you_control()),
                        },
                    ),
                ]),
            )
            .with_text("At the beginning of your upkeep, create a 3/1 red Knight creature token. Then if you're the monarch, this enchantment deals X damage to each opponent, where X is the number of creatures you control."),
        )
}
