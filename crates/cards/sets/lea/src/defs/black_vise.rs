use crate::helpers::*;
use crate::ids::BLACK_VISE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Black Vise: As this artifact enters, choose an opponent.
// At the beginning of the chosen player's upkeep, this artifact deals X damage to that player, where X is the number of cards in their hand minus 4.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BLACK_VISE, "Black Vise", "{1}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Opponent))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins_of(Step::Upkeep, PlayerRef::ChosenPlayer),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ChosenPlayer),
                    amount: Amount::Minus(
                        Box::new(count(
                            ObjectFilter::card_in_hand()
                                .controlled_by(ControllerFilter::ChosenPlayer),
                        )),
                        Box::new(Amount::Fixed(4)),
                    ),
                },
            )
            .with_text("At the beginning of the chosen player's upkeep, this artifact deals X damage to that player, where X is the number of cards in their hand minus 4."),
        )
}
