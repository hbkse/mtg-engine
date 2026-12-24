use crate::ids::BELUNA_GRANDSQUALL_SEEK_THRILLS;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Beluna Grandsquall: Trample
// Permanent spells you cast that have an Adventure cost {1} less to cast.
// // Seek Thrills: Mill seven cards. Then put all cards that have an Adventure from among the milled cards into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BELUNA_GRANDSQUALL_SEEK_THRILLS,
        "Beluna Grandsquall",
        "{G}{U}{R}",
        &["Giant", "Noble"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Trample])
    // Rules 118.7a / 716.2a: a creature spell cast normally still has its
    // Adventure.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell()
            .any_type(&CardType::PERMANENT_TYPES)
            .with_adventure(),
        amount: 1,
        per: None,
    }))
    .with_adventure(
        CardDefinition::instant(
            BELUNA_GRANDSQUALL_SEEK_THRILLS,
            "Seek Thrills",
            "{2}{G}{U}{R}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(7),
                }
                .named("milled"),
                // Rule 701.17a: the milled cards are the ones just moved.
                Effect::ReturnToHand(Objects::Matching(
                    ObjectFilter::in_zone(FilterZone::Any)
                        .with_adventure()
                        .among(Objects::named("milled")),
                )),
            ]),
        ),
    )
}
