use crate::ids::DESCENDANTS_PATH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Descendants' Path: At the beginning of your upkeep, reveal the top card of your library. If it's a creature card that shares a creature type with a creature you control, you may cast it without paying its mana cost. If you don't cast it, put it on the bottom of your library.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::enchantment(DESCENDANTS_PATH, "Descendants' Path", "{2}{G}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(top()),
                Effect::when(
                    Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::card_in_library()
                            .with_type(CardType::Creature)
                            .shares(
                                SharedQuality::CreatureType,
                                ObjectFilter::creature().you_control(),
                            ),
                    },
                    Effect::CastIfAble {
less: 0,
                        what: top(),
                        player: PlayerRef::Controller,
                        free: true,
                        optional: true,
                        exiled_instead_of_graveyard: false,
                        cost: None,
                        any_mana: false,
                        transformed: false,
                        face_down: false,
                        spell_max_mana_value: None,
                        spells: None,
                    },
                ),
                // "If you don't cast it": no spell was cast during this resolution.
                Effect::when(
                    Condition::Not(Box::new(Condition::Happened {
                        event: EventFilter::new(EventKind::SpellCast),
                        window: Window::ThisResolution,
                    })),
                    Effect::PutIntoLibrary {
                        what: top(),
                        position: LibraryPosition::Bottom,
                    },
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, reveal the top card of your library. If it's a creature card that shares a creature type with a creature you control, you may cast it without paying its mana cost. If you don't cast it, put it on the bottom of your library."),
    )
}
