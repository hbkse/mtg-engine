use crate::ids::WILD_PACK_SQUAD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Wild Pack Squad: At the beginning of combat on your turn, up to one target creature gains first strike and vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILD_PACK_SQUAD,
        "Wild Pack Squad",
        "{2}{W}",
        &["Human", "Mercenary"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature().up_to(Amount::Fixed(1))],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::EachTarget, Keyword::FirstStrike),
                Effect::gain_keyword(Objects::EachTarget, Keyword::Vigilance),
            ]),
        )
        .with_text("At the beginning of combat on your turn, up to one target creature gains first strike and vigilance until end of turn."),
    )
}
