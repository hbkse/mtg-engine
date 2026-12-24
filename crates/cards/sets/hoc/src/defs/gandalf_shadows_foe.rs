use crate::helpers::*;
use crate::ids::GANDALF_SHADOWS_FOE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Gandalf, Shadow's Foe: Vigilance
// When Gandalf enters, exile up to three target lands you control, then return them to the battlefield tapped under their owner's control.
// Landfall — Whenever a land you control enters, draw a card and put a +1/+1 counter on Gandalf.
pub fn card() -> CardDefinition {
    let land = || land_you_control().optional();
    CardDefinition::creature(
        GANDALF_SHADOWS_FOE,
        "Gandalf, Shadow's Foe",
        "{5}{U}{U}",
        &["Avatar", "Wizard"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![land(), land(), land()],
            Effect::seq(vec![
                Effect::exile(Objects::EachTarget).named("exiled"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    tapped: true,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            ]),
        )
        .with_text("When Gandalf enters, exile up to three target lands you control, then return them to the battlefield tapped under their owner's control."),
    )
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::seq(vec![Effect::draw(1), Effect::plus_one_counters_on_self(1)]),
        )
        .with_text("Landfall — Whenever a land you control enters, draw a card and put a +1/+1 counter on Gandalf."),
    )
}
