use crate::helpers::*;
use crate::ids::JODAH_THE_UNIFIER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{
    Amount, Effect, ExileUntil, LibraryPosition, Objects, PlayerRef, Quantity,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Jodah, the Unifier: Legendary creatures you control get +X/+X, where X is the number of legendary creatures you control.
// Whenever you cast a legendary spell from your hand, exile cards from the top of your library until you exile a legendary nonland card with lesser mana value. You may cast that card without paying its mana cost. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let legendary_creatures = || {
        ObjectFilter::creature()
            .supertype(Supertype::Legendary)
            .you_control()
    };
    // As cascade (702.85a) judges it: the cast spell's mana value as it was
    // on the stack, X included.
    let lesser = || {
        ObjectFilter::in_zone(FilterZone::Any)
            .supertype(Supertype::Legendary)
            .not_type(CardType::Land)
            .max_mana_value_amount(Amount::Plus(
                Box::new(Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::ManaValue,
                }),
                -1,
            ))
    };
    let exiled = || ObjectFilter::card_in_exile().among(Objects::named("exiled"));
    CardDefinition::creature(
        JODAH_THE_UNIFIER,
        "Jodah, the Unifier",
        "{W}{U}{B}{R}{G}",
        &["Human", "Wizard"],
        5,
        5,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: legendary_creatures(),
        power: count(legendary_creatures()),
        toughness: count(legendary_creatures()),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell()
                    .supertype(Supertype::Legendary)
                    .with(Predicate::CastFromHand),
            ),
            vec![],
            Effect::seq(vec![
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Controller,
                    until: ExileUntil::Matching(lesser()),
                    with_source: false,
                }.named("exiled"),
                Effect::CastIfAble {
less: 0,
                    what: Objects::Matching(exiled().any_of(vec![lesser()])),
                    player: PlayerRef::Controller,
                    free: true,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    spell_max_mana_value: None,
                    spells: None,
                },
                Effect::PutIntoLibrary {
                    what: Objects::Matching(exiled()),
                    position: LibraryPosition::BottomInRandomOrder,
                },
            ]),
        )
        .with_text("Whenever you cast a legendary spell from your hand, exile cards from the top of your library until you exile a legendary nonland card with lesser mana value. You may cast that card without paying its mana cost. Put the rest on the bottom of your library in a random order."),
    )
}
