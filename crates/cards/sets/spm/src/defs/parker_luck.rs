use crate::ids::PARKER_LUCK;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Parker Luck: At the beginning of your end step, two target players each reveal the top card of their library. They each lose life equal to the mana value of the card revealed by the other player. Then they each put the card they revealed into their hand.
pub fn card() -> CardDefinition {
    let top = |i: usize| Objects::TopOfLibrary {
        of: PlayerRef::Target(i),
        count: Box::new(Amount::Fixed(1)),
    };
    let loses_by = |loser: usize, other: usize| Effect::LoseLife {
        player: PlayerRef::Target(loser),
        amount: Amount::Quantity {
            of: top(other),
            what: Quantity::ManaValue,
        },
    };
    // "Two target players" is one instance of the word "target": two
    // different players (rule 115.3).
    CardDefinition::enchantment(PARKER_LUCK, "Parker Luck", "{2}{B}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::You),
            vec![TargetSpec::player(), TargetSpec::player()],
            Effect::seq(vec![
                Effect::Reveal(top(0)),
                Effect::Reveal(top(1)),
                loses_by(0, 1),
                loses_by(1, 0),
                Effect::ReturnToHand(top(0)),
                Effect::ReturnToHand(top(1)),
            ]),
        )
        .with_text("At the beginning of your end step, two target players each reveal the top card of their library. They each lose life equal to the mana value of the card revealed by the other player. Then they each put the card they revealed into their hand."),
    )
}
