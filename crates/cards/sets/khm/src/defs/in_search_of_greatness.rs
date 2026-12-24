use crate::helpers::*;
use crate::ids::IN_SEARCH_OF_GREATNESS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// In Search of Greatness: At the beginning of your upkeep, you may cast a permanent spell from your hand with mana value equal to 1 plus the greatest mana value among other permanents you control without paying its mana cost. If you don't, scry 1.
pub fn card() -> CardDefinition {
    let wanted = Amount::Plus(
        Box::new(Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::permanent().you_control().other()),
            what: Aggregate::GreatestManaValue,
        }),
        1,
    );
    CardDefinition::enchantment(IN_SEARCH_OF_GREATNESS, "In Search of Greatness", "{G}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::CastIfAble {
less: 0,
                        what: Objects::Matching(
                            ObjectFilter::card_in_hand().you_own().not_type(CardType::Land),
                        ),
                        player: PlayerRef::Controller,
                        free: true,
                        optional: true,
                        exiled_instead_of_graveyard: false,
                        cost: None,
                        any_mana: false,
                        transformed: false,
                        face_down: false,
                        // "A permanent spell ... with mana value equal to":
                        // the spell as cast (601.3, 716.3), not the card.
                        spell_max_mana_value: None,
                        spells: Some(
                            ObjectFilter::spell()
                                .any_type(&CardType::PERMANENT_TYPES)
                                .mana_value_amount(wanted),
                        ),
                    },
                    Effect::when(
                        Condition::AmountEquals {
                            amount: Amount::Aggregate {
                                over: Objects::CastThisWay,
                                what: Aggregate::Count,
                            },
                            n: 0,
                        },
                        Effect::scry(1),
                    ),
                ]),
            )
            .with_text("At the beginning of your upkeep, you may cast a permanent spell from your hand with mana value equal to 1 plus the greatest mana value among other permanents you control without paying its mana cost. If you don't, scry 1."),
        )
}
