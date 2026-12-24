use crate::helpers::*;
use crate::ids::AANG_AIRBENDING_MASTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aang, Airbending Master: When Aang enters, airbend another target creature. (Exile it. While it's exiled, its owner may cast it for {2} rather than its mana cost.)
// Whenever one or more creatures you control leave the battlefield without dying, you get an experience counter.
// At the beginning of your upkeep, create a 1/1 white Ally creature token for each experience counter you have.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AANG_AIRBENDING_MASTER,
        "Aang, Airbending Master",
        "{4}{W}",
        &["Human", "Avatar", "Ally"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            Effect::airbend(Objects::Target(0)),
        )
        .with_text("When Aang enters, airbend another target creature. (Exile it. While it's exiled, its owner may cast it for {2} rather than its mana cost.)"),
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(EventFilter::leaves_battlefield_without_dying(
                creatures_you_control(),
            )),
            vec![],
            Effect::experience(PlayerRef::Controller, 1),
        )
        .with_text("Whenever one or more creatures you control leave the battlefield without dying, you get an experience counter."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("tla", token_ids::ALLY),
                Amount::experience(PlayerRef::Controller),
            ),
        )
        .with_text("At the beginning of your upkeep, create a 1/1 white Ally creature token for each experience counter you have."),
    )
}
