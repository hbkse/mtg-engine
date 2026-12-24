use crate::ids::ROOTING_KAVU;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, LibraryPosition, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Rooting Kavu: When this creature dies, you may exile it. If you do, shuffle all creature cards from your graveyard into your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROOTING_KAVU, "Rooting Kavu", "{2}{G}{G}", &["Kavu"], 4, 3).with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached_self()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::This),
                    // "If you do": it was exiled by this resolution.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::CountEvents {
                                event: EventFilter::new(EventKind::ZoneChange).to(FilterZone::Exile),
                                window: Window::ThisResolution,
                            },
                            n: 1,
                        },
                        Effect::PutIntoLibrary {
                            what: Objects::Matching(ObjectFilter::card_in_graveyard().with_type(mtg_engine_core::card::CardType::Creature).you_own()),
                            position: LibraryPosition::Shuffled,
                        },
                    ),
                ])),
            },
        )
        .with_text("When this creature dies, you may exile it. If you do, shuffle all creature cards from your graveyard into your library."),
    )
}
