use crate::helpers::*;
use crate::ids::KEY_TO_THE_CITY;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Key to the City: {T}, Discard a card: Up to one target creature can't be blocked this turn.
// Whenever this artifact becomes untapped, you may pay {2}. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KEY_TO_THE_CITY, "Key to the City", "{2}")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::DiscardCard],
                vec![TargetSpec::creature().optional()],
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            )
            .with_text(
                "{T}, Discard a card: Up to one target creature can't be blocked this turn.",
            ),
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
                "Whenever this artifact becomes untapped, you may pay {2}. If you do, draw a card.",
            ),
        )
}
