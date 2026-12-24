use crate::helpers::*;
use crate::ids::DJERU_AND_HAZORET;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayUntil, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Djeru and Hazoret: As long as you have one or fewer cards in hand, Djeru and Hazoret has vigilance and haste.
// Whenever Djeru and Hazoret attacks, look at the top six cards of your library. You may exile a legendary creature card from among them. Put the rest on the bottom of your library in a random order. Until end of turn, you may cast the exiled card without paying its mana cost.
pub fn card() -> CardDefinition {
    let one_or_fewer = || {
        Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: count(ObjectFilter::in_zone(FilterZone::Hand).you_own()),
            n: 2,
        }))
    };
    CardDefinition::creature(
        DJERU_AND_HAZORET,
        "Djeru and Hazoret",
        "{2}{R}{R}{W}",
        &["Human", "God"],
        5,
        4,
    )
    .legendary()
    .with_ability(self_static(
        one_or_fewer(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Vigilance)),
        },
    ))
    .with_ability(self_static(
        one_or_fewer(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Haste)),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(6),
                    filter: ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .supertype(Supertype::Legendary),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Exile,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                }.named("taken"),
                // "Until end of turn, you may cast the exiled card": a
                // permission, with the usual timing.
                Effect::MayPlay {
                    what: Objects::named("taken"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: true,
                    cast_only: true,
                    terms: Default::default(),
                },
            ]),
        )
        .with_text("Whenever Djeru and Hazoret attacks, look at the top six cards of your library. You may exile a legendary creature card from among them. Put the rest on the bottom of your library in a random order. Until end of turn, you may cast the exiled card without paying its mana cost."),
    )
}
