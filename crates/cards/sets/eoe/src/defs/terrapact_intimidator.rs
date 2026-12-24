use crate::helpers::*;
use crate::ids::TERRAPACT_INTIMIDATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Terrapact Intimidator: When this creature enters, target opponent may have you create two Lander tokens. If they don't, put two +1/+1 counters on this creature. (A Lander token is an artifact with "{2}, {T}, Sacrifice this token: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TERRAPACT_INTIMIDATOR,
        "Terrapact Intimidator",
        "{1}{R}",
        &["Kavu", "Scout"],
        2,
        1,
    )
    .with_ability(
        // Rule 608.2d: the opponent makes the choice as it resolves.
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::ChosenBy {
                chooser: PlayerRef::Target(0),
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::create_tokens(token("eoe", token_ids::LANDER), 2),
                    put_counters(Objects::This, CounterKind::PlusOnePlusOne, 2),
                ])),
            },
        )
        .with_text("When this creature enters, target opponent may have you create two Lander tokens. If they don't, put two +1/+1 counters on this creature."),
    )
}
