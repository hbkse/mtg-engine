use crate::helpers::*;
use crate::ids::BLUE_DRAGON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Blue Dragon: Flying
// Lightning Breath — When this creature enters, until your next turn, target creature an opponent controls gets -3/-0, up to one other target creature gets -2/-0, and up to one other target creature gets -1/-0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLUE_DRAGON, "Blue Dragon", "{5}{U}{U}", &["Dragon"], 5, 5)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![
            TargetSpec::object(opponents_creature()),
            TargetSpec::object(ObjectFilter::creature().other_than_target(0)).optional(),
            TargetSpec::object(
                ObjectFilter::creature()
                    .other_than_target(0)
                    .other_than_target(1),
            )
            .optional(),
        ],
        Effect::UntilYourNextTurn(Box::new(Effect::seq(vec![
            Effect::pump(0, -3, 0),
            Effect::pump(1, -2, 0),
            Effect::pump(2, -1, 0),
        ]))),
    )
    .with_text("Lightning Breath — When this creature enters, until your next turn, target creature an opponent controls gets -3/-0, up to one other target creature gets -2/-0, and up to one other target creature gets -1/-0."))
}
