use crate::helpers::*;
use crate::ids::SUMMON_MAGUS_SISTERS;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Summon: Magus Sisters: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II, III — Choose one at random —
// • Combine Powers! — Put three +1/+1 counters on target creature.
// • Defense! — Put a shield counter on target creature. You gain 3 life.
// • Fight! — This creature fights up to one target creature an opponent controls.
// Haste
pub fn card() -> CardDefinition {
    CardDefinition::saga(SUMMON_MAGUS_SISTERS, "Summon: Magus Sisters", "{4}{G}")
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Faerie"])
        .with_pt(5, 5)
        .with_keywords(&[Haste])
        .with_ability(
            // Rules 700.2b / 603.3c: the mode is chosen at random as the
            // ability is put on the stack, before targets.
            Ability::triggered_modal(
                Trigger::Chapter(vec![1, 2, 3]),
                None,
                vec![
                    (
                        vec![TargetSpec::creature()],
                        put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 3),
                    ),
                    (
                        vec![TargetSpec::creature()],
                        Effect::seq(vec![
                            put_counters(Objects::Target(0), CounterKind::shield(), 1),
                            Effect::gain_life(3),
                        ]),
                    ),
                    (
                        vec![TargetSpec::creature().opponent_controls().optional()],
                        Effect::Fight {
                            a: Objects::This,
                            b: Objects::Target(0),
                        },
                    ),
                ],
                false,
            )
            .modes_at_random()
            .with_text("I, II, III — Choose one at random —\n• Combine Powers! — Put three +1/+1 counters on target creature.\n• Defense! — Put a shield counter on target creature. You gain 3 life.\n• Fight! — This creature fights up to one target creature an opponent controls."),
        )
}
