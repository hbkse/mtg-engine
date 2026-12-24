use crate::helpers::*;
use crate::ids::EDEN_SEAT_OF_THE_SANCTUM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Eden, Seat of the Sanctum: {T}: Add {C}.
// {5}, {T}: Mill two cards. Then you may sacrifice this land. When you do, return another target permanent card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::land(EDEN_SEAT_OF_THE_SANCTUM, "Eden, Seat of the Sanctum")
        .with_subtypes(&["Town"])
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{5}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(2),
                    },
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::Sacrifice {
                            filter: ObjectFilter::attached_self(),
                        },
                        // Rules 603.12 / 400.7: "another" than the card
                        // this land became.
                        then: Some(Box::new(Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::object(
                                permanent_card(FilterZone::Graveyard)
                                    .you_own()
                                    .except(
                                        ObjectFilter::card_in_graveyard()
                                            .among(Objects::named("paid")),
                                    ),
                            )],
                            effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
                        })),
                        otherwise: None,
                    },
                ]),
            )
            .with_text("{5}, {T}: Mill two cards. Then you may sacrifice this land. When you do, return another target permanent card from your graveyard to your hand."),
        )
}
