use crate::ids::KARPLUSAN_MINOTAUR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::*;

// Karplusan Minotaur: Cumulative upkeep—Flip a coin. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// Whenever you win a coin flip, this creature deals 1 damage to any target.
// Whenever you lose a coin flip, this creature deals 1 damage to any target of an opponent's choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARPLUSAN_MINOTAUR,
        "Karplusan Minotaur",
        "{2}{R}{R}",
        &["Minotaur", "Warrior"],
        3,
        3,
    )
    .with_ability(Ability::cumulative_upkeep_with(
        ResolutionCost::Perform {
            effect: Box::new(Effect::flip_coin(None, None)),
            payable: None,
        },
        "Cumulative upkeep—Flip a coin.",
    ))
    // Rules 705.2 / 705.3: each called flip, won or lost.
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::won_flip(Who::You, true)),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("Whenever you win a coin flip, this creature deals 1 damage to any target."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::won_flip(Who::You, false)),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .targets_chosen_by(PlayerRef::EachOpponent)
        .with_text("Whenever you lose a coin flip, this creature deals 1 damage to any target of an opponent's choice."),
    )
}
