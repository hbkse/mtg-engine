use crate::ids::LOREHOLD_THE_HISTORIAN;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Lorehold, the Historian: Flying, haste
// Each instant and sorcery card in your hand has miracle {2}. (You may cast a card for its miracle cost when you draw it if it's the first card you drew this turn.)
// At the beginning of each opponent's upkeep, you may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOREHOLD_THE_HISTORIAN,
        "Lorehold, the Historian",
        "{3}{R}{W}",
        &["Elder", "Dragon"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Flying, Haste])
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::card_in_hand()
            .you_own()
            .any_type(&[Instant, Sorcery]),
        ability: Box::new(Ability::miracle("{2}")),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Opponent),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of each opponent's upkeep, you may discard a card. If you do, draw a card."),
    )
}
