use crate::helpers::*;
use crate::ids::QASALI_AMBUSHER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Qasali Ambusher: Reach
// If a creature is attacking you and you control a Forest and a Plains, you may cast this creature without paying its mana cost and as though it had flash.
pub fn card() -> CardDefinition {
    let condition = || {
        Condition::All(vec![
            one_exists(ObjectFilter::creature().attacking_player(ControllerFilter::You)),
            you_control_one(ObjectFilter::permanent().subtype("Forest")),
            you_control_one(ObjectFilter::permanent().subtype("Plains")),
        ])
    };
    CardDefinition::creature(
        QASALI_AMBUSHER,
        "Qasali Ambusher",
        "{1}{G}{W}",
        &["Cat", "Warrior"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Reach])
    // Rule 118.9: an alternative cost with no mana in it.
    .with_ability(Ability::AlternativeCost {
        cost: ManaCost::default(),
        condition: Some(condition()),
        additional: vec![],
        spend_only_mana_from: None,
    })
    // Rules 601.3d / 118.9: "as though it had flash" only when cast for
    // that alternative cost, judged with the payment as proposed.
    .with_ability(Ability::FlashIf(Condition::All(vec![
        Condition::AlternativeCostPaid(AlternativeCost::Printed),
        condition(),
    ])))
}
