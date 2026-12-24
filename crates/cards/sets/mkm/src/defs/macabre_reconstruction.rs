use crate::helpers::creature_card_in_your_graveyard;
use crate::ids::MACABRE_RECONSTRUCTION;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Macabre Reconstruction: This spell costs {2} less to cast if a creature card was put into your graveyard from anywhere this turn.
// Return up to two target creature cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MACABRE_RECONSTRUCTION, "Macabre Reconstruction", "{3}{B}")
        // Rules 601.2f, 118.7a; 700.11: a creature card is a permanent
        // card, judged as it is in the graveyard.
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::happened_this_turn(
                EventFilter::new(EventKind::ZoneChange)
                    .to(FilterZone::Graveyard)
                    .object(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Creature)
                            .token(false)
                            .you_own(),
                    ),
            )),
        })
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard()).up_to(Amount::Fixed(2))],
            Effect::ReturnToHand(Objects::EachTarget),
        )
}
