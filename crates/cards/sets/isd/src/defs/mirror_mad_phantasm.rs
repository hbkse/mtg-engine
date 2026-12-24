use crate::helpers::*;
use crate::ids::MIRROR_MAD_PHANTASM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, Condition, Effect, LibraryPosition, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Mirror-Mad Phantasm: Flying
// {1}{U}: This creature's owner shuffles it into their library. If that player does, they reveal cards from the top of that library until a card named Mirror-Mad Phantasm is revealed. The player puts that card onto the battlefield and all other cards revealed this way into their graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIRROR_MAD_PHANTASM, "Mirror-Mad Phantasm", "{3}{U}{U}", &["Spirit"], 5, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::activated(
            vec![mana("{1}{U}")],
            vec![],
            Effect::seq(vec![
                Effect::PutIntoLibrary {
                    what: Objects::This,
                    position: LibraryPosition::Shuffled,
                },
                // "If that player does": only when it was shuffled in.
                Effect::when(
                    Condition::Happened {
                        event: EventFilter::new(EventKind::ZoneChange).to(FilterZone::Library),
                        window: Window::ThisResolution,
                    },
                    Effect::RevealUntil {
                        player: PlayerRef::OwnerOfThis,
                        filter: ObjectFilter::card_in_library().named("Mirror-Mad Phantasm"),
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Graveyard,
                        count: None,
                        choose: None,
                    },
                ),
            ]),
        )
        .with_text("{1}{U}: This creature's owner shuffles it into their library. If that player does, they reveal cards from the top of that library until a card named Mirror-Mad Phantasm is revealed. The player puts that card onto the battlefield and all other cards revealed this way into their graveyard."))
}
