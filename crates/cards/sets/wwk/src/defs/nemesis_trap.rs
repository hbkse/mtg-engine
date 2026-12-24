use crate::helpers::*;
use crate::ids::NEMESIS_TRAP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Nemesis Trap: If a white creature is attacking, you may pay {B}{B} rather than pay this spell's mana cost.
// Exile target attacking creature. Create a token that's a copy of that creature. Exile it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NEMESIS_TRAP, "Nemesis Trap", "{4}{B}{B}")
        .with_subtypes(&["Trap"])
        .with_ability(Ability::AlternativeCost {
            cost: cost("{B}{B}"),
            condition: Some(Condition::AmountAtLeast {
                amount: count(ObjectFilter::creature().attacking().color(Color::White)),
                n: 1,
            }),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // Rule 400.7j: the copy is of the creature as it last existed
                // on the battlefield.
                token_copy(Objects::named("exiled"), CopyExceptions::default()).named("created"),
                // Rule 603.7c: the token, fixed now.
                at_next_end_step(Effect::exile(Objects::named("created"))),
            ]),
        )
}
