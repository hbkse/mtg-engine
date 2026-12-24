use crate::helpers::*;
use crate::ids::RAGGED_RECLUSE_ODIOUS_WITCH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::Color;

// Ragged Recluse: At the beginning of your end step, if you discarded a card this turn, transform this creature.
// // Odious Witch: Whenever this creature attacks, defending player loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAGGED_RECLUSE_ODIOUS_WITCH,
        "Ragged Recluse",
        "{1}{B}",
        &["Human", "Peasant"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::happened_this_turn(EventFilter::discarded(Who::You)),
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("At the beginning of your end step, if you discarded a card this turn, transform this creature."),
    )
    .with_back_face(
        CardDefinition::creature(
            RAGGED_RECLUSE_ODIOUS_WITCH,
            "Odious Witch",
            "",
            &["Human", "Warlock"],
            3,
            3,
        )
        .with_color_indicator(&[Color::Black])
        .with_ability(
            Ability::when_attacks(Effect::seq(vec![
                lose(1, PlayerRef::DefendingPlayer),
                Effect::gain_life(1),
            ]))
            .with_text("Whenever this creature attacks, defending player loses 1 life and you gain 1 life."),
        ),
    )
}
