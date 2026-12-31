use crate::ids::FERVENT_CHAMPION;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fervent Champion: First strike, haste
// Whenever this creature attacks, another target attacking Knight you control gets +1/+0 until end of turn.
// Equip abilities you activate that target this creature cost {3} less to activate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FERVENT_CHAMPION,
        "Fervent Champion",
        "{R}",
        &["Human", "Knight"],
        1,
        1,
    )
    .with_keywords(&[FirstStrike, Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Knight")
                    .you_control()
                    .attacking()
                    .other(),
            )],
            Effect::pump(0, 1, 0),
        )
        .with_text("Whenever this creature attacks, another target attacking Knight you control gets +1/+0 until end of turn."),
    )
    .with_ability(Ability::Static(StaticAbility::EquipCostReduction {
        targeting: Some(ObjectFilter::attached_self()),
        equipment: None,
        amount: 3,
    }))
}
