use crate::ids::HELITROOPER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Helitrooper: Flying
// Whenever this creature attacks, another target attacking creature gains flying until end of turn.
// Equip abilities you activate that target this creature cost {2} less to activate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HELITROOPER,
        "Helitrooper",
        "{1}{W}",
        &["Human", "Soldier"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().attacking().other(),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("Whenever this creature attacks, another target attacking creature gains flying until end of turn."),
    )
    .with_ability(Ability::Static(StaticAbility::EquipCostReduction {
        targeting: Some(ObjectFilter::attached_self()),
        equipment: None,
        amount: 2,
    }))
}
