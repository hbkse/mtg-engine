use crate::ids::IT_THAT_BETRAYS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// It That Betrays: Annihilator 2 (Whenever this creature attacks, defending player sacrifices two permanents of their choice.)
// Whenever an opponent sacrifices a nontoken permanent, put that card onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IT_THAT_BETRAYS,
        "It That Betrays",
        "{12}",
        &["Eldrazi"],
        11,
        11,
    )
    .with_ability(Ability::annihilator(2))
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::permanent().opponent_controls().token(false)),
            vec![],
            Effect::put_onto_battlefield(Objects::Triggering),
        )
        .with_text("Whenever an opponent sacrifices a nontoken permanent, put that card onto the battlefield under your control."),
    )
}
