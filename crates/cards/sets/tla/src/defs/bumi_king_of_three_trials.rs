use crate::helpers::*;
use crate::ids::BUMI_KING_OF_THREE_TRIALS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Bumi, King of Three Trials: When Bumi enters, choose up to X, where X is the number of Lesson cards in your graveyard —
// • Put three +1/+1 counters on Bumi.
// • Target player scries 3.
// • Earthbend 3. (Target land you control becomes a 0/0 creature with haste that's still a land. Put three +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BUMI_KING_OF_THREE_TRIALS,
        "Bumi, King of Three Trials",
        "{5}{G}",
        &["Human", "Noble", "Ally"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        // Rule 700.2d: X is computed as the ability is put on the stack.
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (vec![], plus_one(Objects::This, 3)),
                (
                    vec![TargetSpec::player()],
                    Effect::ForEachPlayer {
                        players: PlayerRef::Target(0),
                        effect: Box::new(Effect::scry(3)),
                    },
                ),
                (vec![land_you_control()], Effect::earthbend(0, 3)),
            ],
            false,
        )
        .choosing_amount(count(lessons_in_graveyard()))
        .choosing_up_to()
        .with_text("When Bumi enters, choose up to X, where X is the number of Lesson cards in your graveyard —"),
    )
}
