use crate::helpers::*;
use crate::ids::KNIGHT_OF_AUTUMN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Knight of Autumn: When this creature enters, choose one —
// • Put two +1/+1 counters on this creature.
// • Destroy target artifact or enchantment.
// • You gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_AUTUMN,
        "Knight of Autumn",
        "{1}{G}{W}",
        &["Dryad", "Knight"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![],
                    put_counters(
                        Objects::This,
                        mtg_engine_core::object::CounterKind::PlusOnePlusOne,
                        2,
                    ),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (vec![], Effect::gain_life(4)),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Put two +1/+1 counters on this creature.\n• Destroy target artifact or enchantment.\n• You gain 4 life."),
    )
}
