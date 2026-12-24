use crate::helpers::*;
use crate::ids::GHOSTLY_PILFERER;
use mtg_engine_core::ability::{Ability, Cost, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Ghostly Pilferer: Whenever this creature becomes untapped, you may pay {2}. If you do, draw a card.
// Whenever an opponent casts a spell from anywhere other than their hand, draw a card.
// Discard a card: This creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHOSTLY_PILFERER,
        "Ghostly Pilferer",
        "{1}{U}",
        &["Spirit", "Rogue"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_untapped(ObjectFilter::attached_self()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text(
            "Whenever this creature becomes untapped, you may pay {2}. If you do, draw a card.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell().not_cast_from_hand()),
            vec![],
            Effect::draw(1),
        )
        .with_text(
            "Whenever an opponent casts a spell from anywhere other than their hand, draw a card.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard],
            vec![],
            Effect::restrict(Objects::This, Restriction::CantBeBlocked),
        )
        .with_text("Discard a card: This creature can't be blocked this turn."),
    )
}
