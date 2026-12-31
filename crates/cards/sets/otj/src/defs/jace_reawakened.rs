use crate::helpers::*;
use crate::ids::JACE_REAWAKENED;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Jace Reawakened: You can't cast Jace Reawakened during your first, second, or third turns of the game.
// +1: Draw a card, then discard a card.
// +1: You may exile a nonland card with mana value 3 or less from your hand. If you do, it becomes plotted.
// −6: Until end of turn, whenever you cast a spell, copy it. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(JACE_REAWAKENED, "Jace Reawakened", "{U}{U}", "Jace", 3)
        .legendary()
        // Rule 604.6: your first three turns are your turns while you've
        // taken three or fewer.
        .with_ability(Ability::CastOnly(Condition::Any(vec![
            Condition::Not(Box::new(Condition::YourTurn)),
            Condition::AmountAtLeast {
                amount: Amount::TurnsTaken(PlayerRef::Controller),
                n: 4,
            },
        ])))
        .with_ability(
            Ability::loyalty(1, vec![], draw_then_discard(1, 1))
                .with_text("+1: Draw a card, then discard a card."),
        )
        .with_ability(
            Ability::loyalty(1, vec![], may_exile_from_hand_plotted(3))
                .with_text("+1: You may exile a nonland card with mana value 3 or less from your hand. If you do, it becomes plotted."),
        )
        .with_ability(
            Ability::loyalty(
                -6,
                vec![],
                // Rules 603.7, 707.10c: a delayed trigger each time this
                // turn; the copy may get new targets.
                Effect::Delayed {
                    at: DelayedAt::WheneverThisTurn(Box::new(Trigger::casts(
                        Who::You,
                        ObjectFilter::spell(),
                    ))),
                    effect: Box::new(Effect::copy_spell(Objects::Triggering)),
                    targets: vec![],
                    this_turn: true,
                },
            )
            .with_text("−6: Until end of turn, whenever you cast a spell, copy it. You may choose new targets for the copy."),
        )
}
