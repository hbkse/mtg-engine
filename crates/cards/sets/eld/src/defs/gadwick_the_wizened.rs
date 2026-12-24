use crate::helpers::*;
use crate::ids::GADWICK_THE_WIZENED;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gadwick, the Wizened: When Gadwick enters, draw X cards.
// Whenever you cast a blue spell, tap target nonland permanent an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GADWICK_THE_WIZENED,
        "Gadwick, the Wizened",
        "{X}{U}{U}{U}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::X,
        })
        .with_text("When Gadwick enters, draw X cards."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().color(Color::Blue)),
            vec![TargetSpec::object(nonland_permanent().opponent_controls())],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text(
            "Whenever you cast a blue spell, tap target nonland permanent an opponent controls.",
        ),
    )
}
