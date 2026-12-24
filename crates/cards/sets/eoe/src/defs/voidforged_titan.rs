use crate::ids::VOIDFORGED_TITAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Voidforged Titan: Void — At the beginning of your end step, if a nonland permanent left the battlefield this turn or a spell was warped this turn, you draw a card and lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOIDFORGED_TITAN,
        "Voidforged Titan",
        "{4}{B}",
        &["Robot", "Warrior"],
        5,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::void(),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(1),
                },
            ]),
        )
        .with_text("Void — At the beginning of your end step, if a nonland permanent left the battlefield this turn or a spell was warped this turn, you draw a card and lose 1 life."),
    )
}
