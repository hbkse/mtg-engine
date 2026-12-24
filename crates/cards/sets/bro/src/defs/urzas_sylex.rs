use crate::helpers::*;
use crate::ids::URZAS_SYLEX;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Effect, Objects, PlayerRef, ResolutionCost,
};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Urza's Sylex: {2}{W}{W}, {T}, Exile Urza's Sylex: Each player chooses six lands they control. Destroy all other permanents. Activate only as a sorcery.
// When Urza's Sylex is put into exile from the battlefield, you may pay {2}. If you do, search your library for a planeswalker card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(URZAS_SYLEX, "Urza's Sylex", "{3}")
        .legendary()
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{2}{W}{W}"), Cost::Tap, Cost::ExileThis],
                vec![],
                Effect::seq(vec![
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachPlayer,
                        effect: Box::new(Effect::ChooseObjects {
                            chooser: PlayerRef::ThatPlayer,
                            filter: ObjectFilter::permanent()
                                .with_type(CardType::Land)
                                .controlled_by_that_player(),
                            count: Amount::Fixed(6),
                            add_to_chosen: true,
                            per_type: false,
                            up_to: false,
                            together: vec![],
                        }),
                    }.named("chosen"),
                    Effect::Destroy(Objects::Matching(
                        ObjectFilter::permanent().other_than(Objects::named("chosen")),
                    )),
                ]),
            )
            .with_text("{2}{W}{W}, {T}, Exile Urza's Sylex: Each player chooses six lands they control. Destroy all other permanents. Activate only as a sorcery."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::leaves_battlefield(ObjectFilter::attached_self())
                        .to(FilterZone::Exile),
                ),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{2}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::search_library(
                        ObjectFilter::card_in_library().with_type(CardType::Planeswalker),
                        1,
                        CardDestination::Hand,
                    ))),
                    otherwise: None,
                },
            )
            .with_text("When Urza's Sylex is put into exile from the battlefield, you may pay {2}. If you do, search your library for a planeswalker card, reveal it, put it into your hand, then shuffle."),
        )
}
