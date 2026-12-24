use crate::helpers::*;
use crate::ids::TOURACH_DREAD_CANTOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Tourach, Dread Cantor: Kicker {B}{B} (You may pay an additional {B}{B} as you cast this spell.)
// Protection from white
// Whenever an opponent discards a card, put a +1/+1 counter on Tourach.
// When Tourach enters, if it was kicked, target opponent discards two cards at random.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOURACH_DREAD_CANTOR,
        "Tourach, Dread Cantor",
        "{1}{B}",
        &["Human", "Cleric"],
        2,
        1,
    )
    .legendary()
    .with_ability(Ability::kicker("{B}{B}"))
    .with_ability(protection_from(Color::White))
    .with_ability(
        Ability::triggered(
            Trigger::discards(Who::Opponent),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever an opponent discards a card, put a +1/+1 counter on Tourach."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::opponent()],
            Effect::DiscardAtRandom {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
        )
        .with_text(
            "When Tourach enters, if it was kicked, target opponent discards two cards at random.",
        ),
    )
}
