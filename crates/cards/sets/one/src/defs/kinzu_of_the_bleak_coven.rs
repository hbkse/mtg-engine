use crate::helpers::*;
use crate::ids::KINZU_OF_THE_BLEAK_COVEN;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::FilterZone;

// Kinzu of the Bleak Coven: Flying
// Whenever another nontoken creature you control dies, you may pay 2 life and exile it. If you do, create a token that's a copy of that creature, except it's 1/1 and has toxic 1. (Players dealt combat damage by it also get a poison counter.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KINZU_OF_THE_BLEAK_COVEN,
        "Kinzu of the Bleak Coven",
        "{4}{B}",
        &["Phyrexian", "Vampire"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other().token(false)),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost(""),
                    life: 2,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::exile(Objects::Triggering),
                    // "If you do": it was exiled from the graveyard.
                    Effect::when(
                        Condition::Happened {
                            event: EventFilter::new(EventKind::ZoneChange)
                                .from(FilterZone::Graveyard)
                                .to(FilterZone::Exile),
                            window: Window::ThisResolution,
                        },
                        // Rule 608.2h: "that creature" as it last existed
                        // on the battlefield (ruling), not the exiled card.
                        token_copy(
                            Objects::Triggering,
                            CopyExceptions {
                                power_toughness: Some((1, 1)),
                                add_abilities: vec![Ability::toxic(1)],
                                ..Default::default()
                            },
                        ),
                    ),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever another nontoken creature you control dies, you may pay 2 life and exile it. If you do, create a token that's a copy of that creature, except it's 1/1 and has toxic 1."),
    )
}
