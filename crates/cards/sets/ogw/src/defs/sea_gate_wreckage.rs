use crate::helpers::*;
use crate::ids::SEA_GATE_WRECKAGE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::ObjectFilter;

// Sea Gate Wreckage: {T}: Add {C}.
// {2}{C}, {T}: Draw a card. Activate only if you have no cards in hand.
pub fn card() -> CardDefinition {
    CardDefinition::land(SEA_GATE_WRECKAGE, "Sea Gate Wreckage")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: count(ObjectFilter::card_in_hand().you_control()),
                    n: 1,
                }))),
                ..ActivatedAbility::new(vec![mana("{2}{C}"), Cost::Tap], vec![], Effect::draw(1))
            })
            .with_text("{2}{C}, {T}: Draw a card. Activate only if you have no cards in hand."),
        )
}
