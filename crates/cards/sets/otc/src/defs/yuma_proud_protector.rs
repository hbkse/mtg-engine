use crate::helpers::*;
use crate::ids::YUMA_PROUD_PROTECTOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Yuma, Proud Protector: This spell costs {1} less to cast for each land card in your graveyard.
// Whenever Yuma enters or attacks, you may sacrifice a land. If you do, draw a card.
// Whenever a Desert card is put into your graveyard from anywhere, create a 4/2 green Plant Warrior creature token with reach.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YUMA_PROUD_PROTECTOR,
        "Yuma, Proud Protector",
        "{5}{R}{G}{W}",
        &["Human", "Ranger"],
        6,
        6,
    )
    .legendary()
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: Some(ObjectFilter::card_in_graveyard().with_type(Land).you_own()),
        condition: None,
    })
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().with_type(Land).you_control(),
                },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("Whenever Yuma enters or attacks, you may sacrifice a land. If you do, draw a card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::ZoneChange)
                    .with(EventPredicate::To(FilterZone::Graveyard))
                    .object(
                        // Rule 111.6: a token isn't a card.
                        ObjectFilter::in_zone(FilterZone::Any)
                            .subtype("Desert")
                            .with(Predicate::Card)
                            .you_own(),
                    ),
            ),
            vec![],
            Effect::create_tokens(token("otc", token_ids::PLANT_WARRIOR), 1),
        )
        .with_text("Whenever a Desert card is put into your graveyard from anywhere, create a 4/2 green Plant Warrior creature token with reach."),
    )
}
