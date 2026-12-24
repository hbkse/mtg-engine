use crate::ids::BLOODLINE_RECOLLECTOR_ANCESTRAL_CRAVING;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Bloodline Recollector: At the beginning of each end step, if three or more creatures died this turn, this creature becomes prepared.
// // Ancestral Craving: Target player draws three cards and loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODLINE_RECOLLECTOR_ANCESTRAL_CRAVING,
        "Bloodline Recollector",
        "{1}{B}",
        &["Vampire", "Warlock"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::AmountAtLeast {
                amount: Amount::creatures_died_this_turn(),
                n: 3,
            },
            vec![],
            Effect::BecomePrepared(Objects::This),
        )
        .with_text("At the beginning of each end step, if three or more creatures died this turn, this creature becomes prepared."),
    )
    .with_prepare_spell(
        CardDefinition::instant(
            BLOODLINE_RECOLLECTOR_ANCESTRAL_CRAVING,
            "Ancestral Craving",
            "{B}",
        )
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(3),
                },
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(3),
                },
            ]),
        ),
    )
}
