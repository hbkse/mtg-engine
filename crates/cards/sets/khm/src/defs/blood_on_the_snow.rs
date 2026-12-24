use crate::ids::BLOOD_ON_THE_SNOW;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Blood on the Snow: Choose one —
// • Destroy all creatures.
// • Destroy all planeswalkers.
// Then return a creature or planeswalker card with mana value X or less from your graveyard to the battlefield, where X is the amount of {S} spent to cast this spell. ({S} is mana from a snow source.)
pub fn card() -> CardDefinition {
    // Rule 107.4h: chosen as it resolves, after the destruction.
    let then_return = || Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::Graveyard,
        filter: ObjectFilter::card_in_graveyard()
            .you_own()
            .any_type(&[CardType::Creature, CardType::Planeswalker])
            .max_mana_value_amount(Amount::Quantity {
                of: Objects::This,
                what: Quantity::SnowManaSpentToCast,
            }),
        min: 1,
        max: 1,
        destination: CardDestination::Battlefield,
        rest: RestDestination::Stay,
        together: vec![],
    };
    let destroy_all =
        |t: CardType| Effect::Destroy(Objects::Matching(ObjectFilter::permanent().with_type(t)));
    CardDefinition::sorcery(BLOOD_ON_THE_SNOW, "Blood on the Snow", "{4}{B}{B}")
        .with_supertype(Supertype::Snow)
        .modal(vec![
            (
                vec![],
                Effect::seq(vec![destroy_all(CardType::Creature), then_return()]),
            ),
            (
                vec![],
                Effect::seq(vec![destroy_all(CardType::Planeswalker), then_return()]),
            ),
        ])
}
