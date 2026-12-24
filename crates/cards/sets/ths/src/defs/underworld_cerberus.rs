use crate::ids::UNDERWORLD_CERBERUS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Underworld Cerberus: This creature can't be blocked except by three or more creatures.
// Cards in graveyards can't be the targets of spells or abilities.
// When this creature dies, exile it and each player returns all creature cards from their graveyard to their hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDERWORLD_CERBERUS,
        "Underworld Cerberus",
        "{3}{B}{R}",
        &["Dog"],
        6,
        6,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::MinBlockers(3),
    }))
    .with_ability(Ability::Static(StaticAbility::CantBeTargeted {
        filter: ObjectFilter::card_in_graveyard(),
        spells: Some(ObjectFilter::spell()),
        abilities: Some(ObjectFilter::in_zone(FilterZone::Any)),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This),
                // Each card returns to its owner's hand.
                Effect::ReturnToHand(Objects::Matching(
                    ObjectFilter::card_in_graveyard()
                        .for_any_player()
                        .with_type(CardType::Creature),
                )),
            ]),
        )
        .with_text("When this creature dies, exile it and each player returns all creature cards from their graveyard to their hand."),
    )
}
