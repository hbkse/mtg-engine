use crate::helpers::*;
use crate::ids::THIEF_OF_EXISTENCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Thief of Existence: Devoid (This card has no color.)
// When you cast this spell, exile up to one target noncreature, nonland permanent an opponent controls with mana value 4 or less. If you do, Thief of Existence gains "When this creature leaves the battlefield, target opponent draws a card."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THIEF_OF_EXISTENCE,
        "Thief of Existence",
        "{1}{C}{G}",
        &["Eldrazi"],
        3,
        4,
    )
    .devoid()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![
                TargetSpec::object(
                    nonland_permanent()
                        .not_type(CardType::Creature)
                        .controlled_by(ControllerFilter::Opponent)
                        .max_mana_value(4),
                )
                .optional(),
            ],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("exiled"),
                        n: 1,
                    },
                    // Rules 400.7a, 611.2a: what the spell gains stays with
                    // the permanent it becomes, with no duration.
                    Effect::Continuous {
                        what: Objects::Triggering,
                        kind: ContinuousEffectKind::GainAbility(Box::new(
                            Ability::triggered(
                                Trigger::this_leaves(),
                                vec![TargetSpec::opponent()],
                                Effect::DrawCards {
                                    player: PlayerRef::Target(0),
                                    count: Amount::Fixed(1),
                                },
                            )
                            .with_text("When this creature leaves the battlefield, target opponent draws a card."),
                        )),
                        until_end_of_turn: false,
                    },
                ),
            ]),
        )
        .with_text("When you cast this spell, exile up to one target noncreature, nonland permanent an opponent controls with mana value 4 or less. If you do, Thief of Existence gains \"When this creature leaves the battlefield, target opponent draws a card.\""),
    )
}
