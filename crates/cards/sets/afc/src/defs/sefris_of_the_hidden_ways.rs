use crate::helpers::*;
use crate::ids::SEFRIS_OF_THE_HIDDEN_WAYS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::*;

// Sefris of the Hidden Ways: Whenever one or more creature cards are put into your graveyard from anywhere, venture into the dungeon. This ability triggers only once each turn. (To venture into the dungeon, enter the first room or advance to the next room.)
// Create Undead — Whenever you complete a dungeon, return target creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEFRIS_OF_THE_HIDDEN_WAYS,
        "Sefris of the Hidden Ways",
        "{W}{U}{B}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::ZoneChange)
                    .to(FilterZone::Graveyard)
                    .object(
                        ObjectFilter::card_in_graveyard()
                            .represented_by_card()
                            .you_own()
                            .with_type(CardType::Creature),
                    ),
            ),
            vec![],
            Effect::venture(),
        )
        .triggers_only_once_each_turn()
        .with_text("Whenever one or more creature cards are put into your graveyard from anywhere, venture into the dungeon. This ability triggers only once each turn."),
    )
    // Rule 309.7.
    .with_ability(
        Ability::triggered(
            Trigger::completes_dungeon(Who::You),
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("Create Undead — Whenever you complete a dungeon, return target creature card from your graveyard to the battlefield."),
    )
}
