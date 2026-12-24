use crate::helpers::*;
use crate::ids::NIGHTMARE_SHEPHERD;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::FilterZone;

// Nightmare Shepherd: Flying
// Whenever another nontoken creature you control dies, you may exile it. If you do, create a token that's a copy of that creature, except it's 1/1 and it's a Nightmare in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTMARE_SHEPHERD,
        "Nightmare Shepherd",
        "{2}{B}{B}",
        &["Demon"],
        4,
        4,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other().token(false)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::Triggering),
                    // "If you do": it was exiled from the graveyard.
                    Effect::when(
                        Condition::Happened {
                            event: EventFilter::new(EventKind::ZoneChange)
                                .from(FilterZone::Graveyard)
                                .to(FilterZone::Exile),
                            window: Window::ThisResolution,
                        },
                        // Rule 608.2h: the creature as it last existed.
                        token_copy(
                            Objects::Triggering,
                            CopyExceptions {
                                power_toughness: Some((1, 1)),
                                add_subtypes: strings(&["Nightmare"]),
                                ..Default::default()
                            },
                        ),
                    ),
                ])),
            },
        )
        .with_text("Whenever another nontoken creature you control dies, you may exile it. If you do, create a token that's a copy of that creature, except it's 1/1 and it's a Nightmare in addition to its other types."),
    )
}
