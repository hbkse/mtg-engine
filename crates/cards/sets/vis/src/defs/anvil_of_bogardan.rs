use crate::helpers::*;
use crate::ids::ANVIL_OF_BOGARDAN;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::turn::Step;

// Anvil of Bogardan: Players have no maximum hand size.
// At the beginning of each player's draw step, that player draws an additional card, then discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ANVIL_OF_BOGARDAN, "Anvil of Bogardan", "{2}")
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Any,
            ability: Box::new(StaticAbility::NoMaximumHandSize),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Draw, Who::Any),
                vec![],
                Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::ActivePlayer,
                        count: Amount::Fixed(1),
                    },
                    discard_for(1, PlayerRef::ActivePlayer),
                ]),
            )
            .with_text("At the beginning of each player's draw step, that player draws an additional card, then discards a card."),
        )
}
