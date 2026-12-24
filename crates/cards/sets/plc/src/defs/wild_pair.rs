use crate::ids::WILD_PAIR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, Quantity};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Wild Pair: Whenever a creature enters, if you cast it from your hand, you may search your library for a creature card with the same total power and toughness, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    // Its total power and toughness as it is now or last existed (rule
    // 608.2h).
    let of_it = |what: Quantity| Amount::Quantity {
        of: Objects::Triggering,
        what,
    };
    // Power + toughness, as power - (-toughness).
    let total = Amount::Minus(
        Box::new(of_it(Quantity::Power)),
        Box::new(Amount::Scaled(Box::new(of_it(Quantity::Toughness)), -1)),
    );
    CardDefinition::enchantment(WILD_PAIR, "Wild Pair", "{4}{G}{G}").with_ability(
        Ability::triggered(
            // Rule 603.4: being cast from your hand never changes, so the
            // intervening "if" is the trigger's own filter.
            Trigger::enters(
                ObjectFilter::creature()
                    .cast_from_hand()
                    .cast_by(ControllerFilter::You),
            ),
            vec![],
            Effect::Optional {
                // Rules 701.23a / 208.1.
                effect: Box::new(Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .power_plus_toughness_amount(total),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Battlefield,
                }),
            },
        )
        .with_text("Whenever a creature enters, if you cast it from your hand, you may search your library for a creature card with the same total power and toughness, put it onto the battlefield, then shuffle."),
    )
}
