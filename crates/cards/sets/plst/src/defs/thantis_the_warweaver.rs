use crate::helpers::*;
use crate::ids::THANTIS_THE_WARWEAVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Thantis, the Warweaver: Reach, vigilance
// All creatures attack each combat if able.
// Whenever a creature attacks you or a planeswalker you control, put a +1/+1 counter on Thantis.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THANTIS_THE_WARWEAVER, "Thantis, the Warweaver", "{3}{B}{R}{G}", &["Spider"], 5, 5)
        .legendary()
        .with_keywords(&[Keyword::Reach, Keyword::Vigilance])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature(),
            restriction: Restriction::AttacksEachCombatIfAble,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::creature().attacking_you_or_your_planeswalker()),
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("Whenever a creature attacks you or a planeswalker you control, put a +1/+1 counter on Thantis."),
        )
}
