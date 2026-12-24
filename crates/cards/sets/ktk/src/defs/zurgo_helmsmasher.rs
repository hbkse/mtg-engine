use crate::helpers::*;
use crate::ids::ZURGO_HELMSMASHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Zurgo Helmsmasher: Haste
// Zurgo attacks each combat if able.
// During your turn, Zurgo has indestructible.
// Whenever a creature dealt damage by Zurgo this turn dies, put a +1/+1 counter on Zurgo.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZURGO_HELMSMASHER, "Zurgo Helmsmasher", "{2}{R}{W}{B}", &["Orc", "Warrior"], 7, 2)
    .legendary().with_keywords(&[Keyword::Haste])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Indestructible)),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().damaged_by_source()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever a creature dealt damage by Zurgo this turn dies, put a +1/+1 counter on Zurgo."),
    )
}
