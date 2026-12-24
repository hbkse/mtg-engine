use crate::helpers::*;
use crate::ids::WHARF_INFILTRATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Wharf Infiltrator: Skulk (This creature can't be blocked by creatures with greater power.)
// Whenever this creature deals combat damage to a player, you may draw a card. If you do, discard a card.
// Whenever you discard a creature card, you may pay {2}. If you do, create a 3/2 colorless Eldrazi Horror creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHARF_INFILTRATOR,
        "Wharf Infiltrator",
        "{1}{U}",
        &["Human", "Horror"],
        1,
        1,
    )
    .with_ability(Ability::skulk())
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            may_draw_then_discard(),
        )
        .with_text("Whenever this creature deals combat damage to a player, you may draw a card. If you do, discard a card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::discarded(Who::You).object(
                    ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
                ),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::create_tokens(
                    token("emn", token_ids::ELDRAZI_HORROR),
                    1,
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever you discard a creature card, you may pay {2}. If you do, create a 3/2 colorless Eldrazi Horror creature token."),
    )
}
