use crate::helpers::*;
use crate::ids::CHARFORGER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayUntil};
use mtg_engine_core::target::FilterZone;

// Charforger: When this creature enters, create a 1/1 red Phyrexian Goblin creature token.
// Whenever another creature or artifact you control is put into a graveyard from the battlefield, put an oil counter on this creature.
// Remove three oil counters from this creature: Exile the top card of your library. You may play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHARFORGER,
        "Charforger",
        "{1}{B}{R}",
        &["Phyrexian", "Beast"],
        2,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("one", token_ids::PHYREXIAN_GOBLIN),
            1,
        ))
        .with_text("When this creature enters, create a 1/1 red Phyrexian Goblin creature token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                artifact_or_creature().you_control().other(),
                FilterZone::Battlefield,
            ),
            vec![],
            put_counters(Objects::This, oil(), 1),
        )
        .with_text("Whenever another creature or artifact you control is put into a graveyard from the battlefield, put an oil counter on this creature."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: oil(),
                count: 3,
            }],
            vec![],
            may_play_top(1, None, PlayUntil::EndOfTurn),
        )
        .with_text("Remove three oil counters from this creature: Exile the top card of your library. You may play that card this turn."),
    )
}
