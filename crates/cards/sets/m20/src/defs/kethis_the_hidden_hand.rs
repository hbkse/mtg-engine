use crate::ids::KETHIS_THE_HIDDEN_HAND;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::target::ObjectFilter;

// Kethis, the Hidden Hand: Legendary spells you cast cost {1} less to cast.
// Exile two legendary cards from your graveyard: Until end of turn, each legendary card in your graveyard gains "You may play this card from your graveyard."
pub fn card() -> CardDefinition {
    let legendary_in_graveyard = || {
        ObjectFilter::card_in_graveyard()
            .you_own()
            .supertype(Supertype::Legendary)
    };
    CardDefinition::creature(
        KETHIS_THE_HIDDEN_HAND,
        "Kethis, the Hidden Hand",
        "{W}{B}{G}",
        &["Elf", "Advisor"],
        3,
        4,
    )
    .legendary()
    // Rule 118.7a.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().supertype(Supertype::Legendary),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::activated(
            // Rules 118.3 / 602.2b: two costs, two different cards.
            vec![
                Cost::ExileMatching(legendary_in_graveyard()),
                Cost::ExileMatching(legendary_in_graveyard()),
            ],
            vec![],
            // Rule 611.2c: the legendary cards in the graveyard as it
            // resolves; each may be played while it stays there this turn.
            Effect::MayPlay {
                what: Objects::Matching(legendary_in_graveyard()),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: false,
                cast_only: false,
                terms: PlayTerms::default(),
            },
        )
        .with_text("Exile two legendary cards from your graveyard: Until end of turn, each legendary card in your graveyard gains \"You may play this card from your graveyard.\""),
    )
}
