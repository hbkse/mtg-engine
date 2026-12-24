use crate::helpers::*;
use crate::ids::EOWYN_LADY_OF_ROHAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Éowyn, Lady of Rohan: At the beginning of combat on your turn, target creature gains your choice of first strike or vigilance until end of turn. If that creature is equipped, it gains first strike and vigilance until end of turn instead.
// Equip abilities you activate cost {1} less to activate.
pub fn card() -> CardDefinition {
    let gains = |k| Effect::gain_keyword(Objects::Target(0), k);
    CardDefinition::creature(EOWYN_LADY_OF_ROHAN, "Éowyn, Lady of Rohan", "{2}{W}", &["Human", "Noble"], 2, 4)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature()],
            Effect::if_else(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().equipped(true),
                },
                Effect::seq(vec![gains(Keyword::FirstStrike), gains(Keyword::Vigilance)]),
                Effect::ChoiceOf(vec![gains(Keyword::FirstStrike), gains(Keyword::Vigilance)]),
            ),
        )
        .with_text("At the beginning of combat on your turn, target creature gains your choice of first strike or vigilance until end of turn. If that creature is equipped, it gains first strike and vigilance until end of turn instead."),
    )
    .with_ability(Ability::Static(StaticAbility::EquipCostReduction {
        targeting: None,
        equipment: None,
        amount: 1,
    }))
}
