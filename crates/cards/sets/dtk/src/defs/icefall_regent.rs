use crate::helpers::*;
use crate::ids::ICEFALL_REGENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Icefall Regent: Flying
// When this creature enters, tap target creature an opponent controls. That creature doesn't untap during its controller's untap step for as long as you control this creature.
// Spells your opponents cast that target this creature cost {2} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ICEFALL_REGENT, "Icefall Regent", "{3}{U}{U}", &["Dragon"], 4, 3)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::doesnt_untap_for_as_long_as(
                    Objects::Target(0),
                    Objects::This,
                    ObjectFilter::permanent().you_control(),
                ),
            ]),
        )
        .with_text("When this creature enters, tap target creature an opponent controls. That creature doesn't untap during its controller's untap step for as long as you control this creature."),
    )
    .with_ability(Ability::Static(StaticAbility::TargetingThisCostsMore { casters: Who::Opponent, amount: 2 }))
}
