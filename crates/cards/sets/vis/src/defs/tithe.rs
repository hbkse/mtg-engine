use crate::helpers::*;
use crate::ids::TITHE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tithe: Search your library for a Plains card. If target opponent controls more lands than you, you may search your library for an additional Plains card. Reveal those cards, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TITHE, "Tithe", "{W}").spell(
        vec![TargetSpec::opponent()],
        Effect::Search {
            filter: ObjectFilter::card_in_library().subtype("Plains"),
            max: Amount::IfElse {
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(count(
                            ObjectFilter::permanent()
                                .with_type(CardType::Land)
                                .controlled_by_target(0),
                        )),
                        Box::new(count(
                            ObjectFilter::permanent()
                                .with_type(CardType::Land)
                                .you_control(),
                        )),
                    ),
                    n: 1,
                }),
                then: Box::new(Amount::Fixed(2)),
                otherwise: Box::new(Amount::Fixed(1)),
            },
            together: vec![],
            destination: CardDestination::Hand,
            shuffle: true,
        },
    )
}
