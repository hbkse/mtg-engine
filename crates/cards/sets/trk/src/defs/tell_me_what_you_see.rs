use crate::helpers::*;
use crate::ids::TELL_ME_WHAT_YOU_SEE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Tell Me What You See: When this enchantment enters, target opponent may have you draw a card. If they don't, they lose 4 life and you surveil 1.
// Whenever you face a dilemma, you may return this enchantment to its owner's hand. (You face a dilemma as you choose one or more modes for a spell or ability.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TELL_ME_WHAT_YOU_SEE, "Tell Me What You See", "{1}{B}")
        .with_ability(
            // Rule 608.2d: the opponent makes the choice as it resolves.
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::opponent()],
                Effect::ChosenBy {
                    chooser: PlayerRef::Target(0),
                    effect: Box::new(Effect::ChoiceOf(vec![
                        Effect::draw(1),
                        Effect::seq(vec![lose(4, PlayerRef::Target(0)), Effect::surveil(1)]),
                    ])),
                },
            )
            .with_text("When this enchantment enters, target opponent may have you draw a card. If they don't, they lose 4 life and you surveil 1."),
        )
        .with_ability(
            // Rule 700.17.
            Ability::triggered(
                Trigger::faces_dilemma(Who::You),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::ReturnToHand(Objects::This)),
                },
            )
            .with_text(
                "Whenever you face a dilemma, you may return this enchantment to its owner's hand.",
            ),
        )
}
