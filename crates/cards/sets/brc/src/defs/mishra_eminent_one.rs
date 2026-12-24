use crate::helpers::*;
use crate::ids::MISHRA_EMINENT_ONE;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Mishra, Eminent One: At the beginning of combat on your turn, create a token that's a copy of target noncreature artifact you control, except its name is Mishra's Warform and it's a 4/4 Construct artifact creature in addition to its other types. It gains haste until end of turn. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MISHRA_EMINENT_ONE, "Mishra, Eminent One", "{2}{U}{B}{R}", &["Human", "Artificer"], 5, 4)
.legendary()
.with_ability(Ability::triggered(
    Trigger::step_begins(Step::BeginningOfCombat, Who::You),
    vec![TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact).not_type(CardType::Creature).you_control())],
    Effect::seq(vec![
        token_copy(Objects::Target(0), CopyExceptions {
            name: Some("Mishra's Warform".into()),
            power_toughness: Some((4, 4)),
            add_types: vec![CardType::Artifact, CardType::Creature],
            add_subtypes: strings(&["Construct"]),
            ..Default::default()
        }).named("created"),
        Effect::gain_keyword(Objects::named("created"), Keyword::Haste),
        at_next_end_step(Effect::sacrifice(Objects::named("created"))),
    ]),
).with_text("At the beginning of combat on your turn, create a token that's a copy of target noncreature artifact you control, except its name is Mishra's Warform and it's a 4/4 Construct artifact creature in addition to its other types. It gains haste until end of turn. Sacrifice it at the beginning of the next end step."))
}
