use crate::helpers::*;
use crate::ids::PIZZA_FACE_GASTROMANCER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Pizza Face, Gastromancer: When Pizza Face enters, create a Food token.
// Disappear — At the beginning of your end step, if a permanent left the battlefield under your control this turn, put three +1/+1 counters on up to one other target artifact or creature. If it isn't a creature, it becomes a 0/0 Mutant creature in addition to its other types.
// {10}, {T}, Sacrifice Pizza Face: You gain 15 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PIZZA_FACE_GASTROMANCER,
        "Pizza Face, Gastromancer",
        "{3}{B}{G}",
        &["Food", "Mutant"],
        2,
        4,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("tmt", token_ids::FOOD), 1),
        )
        .with_text("When Pizza Face enters, create a Food token."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            disappear(),
            vec![TargetSpec::object(artifact_or_creature().other()).optional()],
            Effect::seq(vec![
                put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 3),
                becomes_creature_if_not(Objects::Target(0), "Mutant"),
            ]),
        )
        .with_text("Disappear — At the beginning of your end step, if a permanent left the battlefield under your control this turn, put three +1/+1 counters on up to one other target artifact or creature. If it isn't a creature, it becomes a 0/0 Mutant creature in addition to its other types."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{10}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::gain_life(15),
        )
        .with_text("{10}, {T}, Sacrifice Pizza Face: You gain 15 life."),
    )
}
