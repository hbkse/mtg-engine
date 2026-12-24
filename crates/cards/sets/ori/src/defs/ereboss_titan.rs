use crate::helpers::*;
use crate::ids::EREBOSS_TITAN;
use mtg_engine_core::ability::{Ability, Keyword::Indestructible, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Erebos's Titan: As long as your opponents control no creatures, this creature has indestructible. (Damage and effects that say "destroy" don't destroy it.)
// Whenever a creature card leaves an opponent's graveyard, you may discard a card. If you do, return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EREBOSS_TITAN,
        "Erebos's Titan",
        "{1}{B}{B}{B}",
        &["Giant"],
        5,
        5,
    )
    .with_ability(self_static(
        Condition::Not(Box::new(one_exists(
            ObjectFilter::creature().opponent_controls(),
        ))),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Indestructible)),
        },
    ))
    .with_ability(
        // Rule 113.6k: it works only from the graveyard. The card is
        // judged as it last existed in that graveyard (400.7).
        Ability::triggered_from_graveyard(
            Trigger::On(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Graveyard)
                    .object(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(Creature)
                            .owned_by(ControllerFilter::Opponent),
                    ),
            ),
            None,
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::ReturnToHand(Objects::This))),
                otherwise: None,
            },
        )
        .with_text("Whenever a creature card leaves an opponent's graveyard, you may discard a card. If you do, return this card from your graveyard to your hand."),
    )
}
