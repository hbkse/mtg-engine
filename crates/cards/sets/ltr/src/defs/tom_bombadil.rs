use crate::ids::TOM_BOMBADIL;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Tom Bombadil: As long as there are four or more lore counters among Sagas you control, Tom Bombadil has hexproof and indestructible.
// Whenever the final chapter ability of a Saga you control resolves, reveal cards from the top of your library until you reveal a Saga card. Put that card onto the battlefield and the rest on the bottom of your library in a random order. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    let sagas = || ObjectFilter::permanent().subtype("Saga").you_control();
    let has = |keyword: Keyword| {
        Ability::Static(StaticAbility::Conditional {
            condition: Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(sagas()),
                    what: Aggregate::TotalCounters(CounterKind::lore()),
                },
                n: 4,
            },
            ability: Box::new(StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(keyword)),
            }),
        })
    };
    CardDefinition::creature(
        TOM_BOMBADIL,
        "Tom Bombadil",
        "{W}{U}{B}{R}{G}",
        &["God", "Bard"],
        4,
        4,
    )
    .legendary()
    .with_ability(has(Keyword::Hexproof))
    .with_ability(has(Keyword::Indestructible))
    .with_ability(
        Ability::triggered(
            Trigger::final_chapter_resolves(sagas()),
            vec![],
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library().subtype("Saga"),
                destination: CardDestination::Battlefield,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                count: None,
                choose: None,
            },
        )
        .triggers_only_once_each_turn()
        .with_text("Whenever the final chapter ability of a Saga you control resolves, reveal cards from the top of your library until you reveal a Saga card. Put that card onto the battlefield and the rest on the bottom of your library in a random order. This ability triggers only once each turn."),
    )
}
