use crate::helpers::*;
use crate::ids::BANON_THE_RETURNERS_LEADER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{EventRole, FilterZone, ObjectFilter};

// Banon, the Returners' Leader: Pray — Once during each of your turns, you may cast a creature spell from among cards in your graveyard that were put there from anywhere other than the battlefield this turn.
// Whenever you attack, you may pay {1} and discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    // Rule 400.7: the card as the object it became in the graveyard.
    let put_there_this_turn = ObjectFilter::card_in_graveyard()
        .you_own()
        .with_type(CardType::Creature)
        .events_this_turn(
            EventFilter::new(EventKind::ZoneChange)
                .without(EventPredicate::From(FilterZone::Battlefield))
                .to(FilterZone::Graveyard),
            EventRole::Object,
        );
    CardDefinition::creature(
        BANON_THE_RETURNERS_LEADER,
        "Banon, the Returners' Leader",
        "{R}{W}",
        &["Human", "Cleric", "Rebel"],
        1,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: put_there_this_turn,
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::PermissionUnusedThisTurn,
        ])),
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            // Rule 118.12: both parts together, or neither.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::All(vec![
                    ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    ResolutionCost::Discard { count: 1 },
                ]),
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text(
            "Whenever you attack, you may pay {1} and discard a card. If you do, draw a card.",
        ),
    )
}
