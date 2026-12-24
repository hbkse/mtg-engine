use crate::ids::CHEERING_FANATIC;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Cheering Fanatic: Whenever this creature attacks, choose a card name. Spells with the chosen name cost {1} less to cast this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHEERING_FANATIC,
        "Cheering Fanatic",
        "{1}{R}",
        &["Goblin"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseCardName(EnterChoiceKind::CardName),
                // Anyone's spells; the name is fixed as the effect begins
                // (611.2c).
                Effect::this_turn_only(StaticAbility::ForPlayers {
                    players: ControllerFilter::Any,
                    ability: Box::new(StaticAbility::CostReduction {
                        spells: ObjectFilter::spell().chosen_name(),
                        amount: 1,
                        per: None,
                    }),
                }),
            ]),
        )
        .with_text("Whenever this creature attacks, choose a card name. Spells with the chosen name cost {1} less to cast this turn."),
    )
}
