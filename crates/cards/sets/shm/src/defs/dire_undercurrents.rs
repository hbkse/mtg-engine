use crate::ids::DIRE_UNDERCURRENTS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dire Undercurrents: Whenever a blue creature you control enters, you may have target player draw a card.
// Whenever a black creature you control enters, you may have target player discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DIRE_UNDERCURRENTS, "Dire Undercurrents", "{3}{U/B}{U/B}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::creature().you_control().color(Color::Blue),
                ),
                vec![TargetSpec::player()],
                Effect::Optional {
                    effect: Box::new(Effect::DrawCards {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(1),
                    }),
                },
            )
            .with_text("Whenever a blue creature you control enters, you may have target player draw a card."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::creature().you_control().color(Color::Black),
                ),
                vec![TargetSpec::player()],
                Effect::Optional {
                    effect: Box::new(Effect::Discard {
                        player: PlayerRef::Target(0),
                        count: Some(mtg_engine_core::effect::Amount::Fixed(1)),
                    }),
                },
            )
            .with_text("Whenever a black creature you control enters, you may have target player discard a card."),
        )
}
