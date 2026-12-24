use crate::ids::KELLAN_THE_KID;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, Quantity,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Kellan, the Kid: Flying, lifelink
// Whenever you cast a spell from anywhere other than your hand, you may cast a permanent spell with equal or lesser mana value from your hand without paying its mana cost. If you don't, you may put a land card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KELLAN_THE_KID,
        "Kellan, the Kid",
        "{G}{W}{U}",
        &["Human", "Faerie", "Rogue"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Flying, Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().not_cast_from_hand()),
            vec![],
            Effect::seq(vec![
                Effect::CastIfAble {
less: 0,
                    what: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                    player: PlayerRef::Controller,
                    free: true,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    // "A permanent spell with equal or lesser mana value":
                    // the spell as cast (601.3, 716.3), not the card.
                    spell_max_mana_value: None,
                    spells: Some(
                        ObjectFilter::spell()
                            .any_type(&CardType::PERMANENT_TYPES)
                            .max_mana_value_amount(Amount::Quantity {
                                of: Objects::Triggering,
                                what: Quantity::ManaValue,
                            }),
                    ),
                }.named("cast"),
                // "If you don't": it wasn't cast.
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::named("cast"),
                        n: 0,
                    },
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Controller),
                        filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ),
            ]),
        )
        .with_text("Whenever you cast a spell from anywhere other than your hand, you may cast a permanent spell with equal or lesser mana value from your hand without paying its mana cost. If you don't, you may put a land card from your hand onto the battlefield."),
    )
}
