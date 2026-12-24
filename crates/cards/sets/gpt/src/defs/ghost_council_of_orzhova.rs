use crate::helpers::*;
use crate::ids::GHOST_COUNCIL_OF_ORZHOVA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Ghost Council of Orzhova: When Ghost Council of Orzhova enters, target opponent loses 1 life and you gain 1 life.
// {1}, Sacrifice a creature: Exile Ghost Council of Orzhova. Return it to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHOST_COUNCIL_OF_ORZHOVA,
        "Ghost Council of Orzhova",
        "{W}{W}{B}{B}",
        &["Spirit"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                lose(1, PlayerRef::Target(0)),
                Effect::gain_life(1),
            ]),
        )
        .with_text("When Ghost Council of Orzhova enters, target opponent loses 1 life and you gain 1 life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::SacrificeMatching(creatures_you_control())],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                // Rule 603.7c: the card exiled now.
                at_next_end_step(Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }),
            ]),
        )
        .with_text("{1}, Sacrifice a creature: Exile Ghost Council of Orzhova. Return it to the battlefield under its owner's control at the beginning of the next end step."),
    )
}
