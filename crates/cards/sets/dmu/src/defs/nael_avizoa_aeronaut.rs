use crate::helpers::*;
use crate::ids::NAEL_AVIZOA_AERONAUT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Nael, Avizoa Aeronaut: Flying
// Domain — Whenever Nael deals combat damage to a player, look at the top X cards of your library, where X is the number of basic land types among lands you control. Put up to one of them on top of your library and the rest on the bottom in a random order. Then if there are five basic land types among lands you control, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NAEL_AVIZOA_AERONAUT,
        "Nael, Avizoa Aeronaut",
        "{2}{G}{U}",
        &["Elf", "Scout"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(domain()),
                    filter: ObjectFilter::card_in_library(),
                    min: 0,
                    max: 1,
                    destination: CardDestination::TopOfLibrary,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: domain(),
                        n: 5,
                    },
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("Domain — Whenever Nael deals combat damage to a player, look at the top X cards of your library, where X is the number of basic land types among lands you control. Put up to one of them on top of your library and the rest on the bottom in a random order. Then if there are five basic land types among lands you control, draw a card."),
    )
}
