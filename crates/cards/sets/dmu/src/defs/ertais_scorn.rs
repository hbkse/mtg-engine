use crate::helpers::*;
use crate::ids::ERTAIS_SCORN;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ertai's Scorn: This spell costs {U} less to cast if an opponent cast two or more spells this turn.
// Counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ERTAIS_SCORN, "Ertai's Scorn", "{1}{U}{U}")
        .with_ability(Ability::CostsLessMana {
            mana: cost("{U}"),
            times: Amount::IfElse {
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::CountEvents {
                        event: EventFilter::cast(Who::Opponent, ObjectFilter::spell()),
                        window: Window::ThisTurn,
                    },
                    n: 2,
                }),
                then: Box::new(Amount::Fixed(1)),
                otherwise: Box::new(Amount::Fixed(0)),
            },
        })
        .spell(vec![TargetSpec::spell()], Effect::counter(0))
}
