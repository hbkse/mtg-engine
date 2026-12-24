use crate::ids::COUNTERPOINT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Counterpoint: Counter target spell. You may cast a creature, instant, sorcery, or planeswalker spell from your graveyard with mana value less than or equal to that spell's mana value without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COUNTERPOINT, "Counterpoint", "{3}{U}{B}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            // Whether or not it was countered (it may be uncounterable).
            Effect::counter(0),
            // Rule 608.2g: cast while this resolves.
            Effect::CastAnyNumber {
                what: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
                free: true,
                play_lands: false,
                spells: Some(
                    ObjectFilter::spell()
                        .any_type(&[
                            CardType::Creature,
                            CardType::Instant,
                            CardType::Sorcery,
                            CardType::Planeswalker,
                        ])
                        // Rule 202.3e: the target's X is the one chosen for it.
                        .max_mana_value_amount(Amount::Quantity {
                            of: Objects::Target(0),
                            what: Quantity::ManaValue,
                        }),
                ),
                max_total_mana_value: None,
                exiled_instead_of_graveyard: false,
                max: Some(1),
            },
        ]),
    )
}
