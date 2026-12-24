use crate::helpers::*;
use crate::ids::MAGUS_OF_THE_MIND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Magus of the Mind: {U}, {T}, Sacrifice this creature: Shuffle your library, then exile the top X cards, where X is one plus the number of spells cast this turn. Until end of turn, you may play lands and cast spells from among cards exiled this way without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGUS_OF_THE_MIND,
        "Magus of the Mind",
        "{4}{U}{U}",
        &["Human", "Wizard"],
        4,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                Effect::Shuffle {
                    player: PlayerRef::Controller,
                },
                // Every player's spells, counted as the ability resolves
                // (608.2h).
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Plus(
                        Box::new(Amount::CountEvents {
                            event: EventFilter::new(EventKind::SpellCast),
                            window: Window::ThisTurn,
                        }),
                        1,
                    )),
                })
                .named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: true,
                    cast_only: false,
                    terms: Default::default(),
                },
            ]),
        )
        .with_text("{U}, {T}, Sacrifice this creature: Shuffle your library, then exile the top X cards, where X is one plus the number of spells cast this turn. Until end of turn, you may play lands and cast spells from among cards exiled this way without paying their mana costs."),
    )
}
