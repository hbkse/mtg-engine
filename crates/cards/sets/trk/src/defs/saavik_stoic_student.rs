use crate::ids::SAAVIK_STOIC_STUDENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Saavik, Stoic Student: Flash
// Federation — When Saavik enters, she deals X damage to target attacking or blocking creature an opponent controls, where X is the number of creature types among non-Borg creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAAVIK_STOIC_STUDENT,
        "Saavik, Stoic Student",
        "{4}{W}",
        &["Vulcan", "Advisor"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature().in_combat().opponent_controls(),
            )],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::creature().you_control().not_subtype("Borg"),
                    ),
                    what: Aggregate::DistinctSubtypes(CardType::Creature),
                },
            },
        )
        .with_text("Federation — When Saavik enters, she deals X damage to target attacking or blocking creature an opponent controls, where X is the number of creature types among non-Borg creatures you control."),
    )
}
