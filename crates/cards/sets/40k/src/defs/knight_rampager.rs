use crate::ids::KNIGHT_RAMPAGER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Knight Rampager: Trample
// Frenzied Rampage — At the beginning of combat on your turn, choose an opponent at random. This creature attacks that player this combat if able.
// When this creature dies, it deals 4 damage to target opponent chosen at random.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_RAMPAGER,
        "Knight Rampager",
        "{4}{R}",
        &["Knight"],
        6,
        5,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![], // Rule 508.1d: one requirement, obeyed only by attacking that player,
            // the only opponent there is (102.2).
            Effect::UntilEndOfCombat(Box::new(Effect::restrict(
                Objects::This,
                Restriction::AttacksPlayerIfAble(Who::Opponent),
            ))),
        )
        .with_text("Frenzied Rampage — At the beginning of combat on your turn, choose an opponent at random. This creature attacks that player this combat if able."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::opponent().at_random()],
            Effect::damage(4, 0),
        )
        .with_text("When this creature dies, it deals 4 damage to target opponent chosen at random."),
    )
}
