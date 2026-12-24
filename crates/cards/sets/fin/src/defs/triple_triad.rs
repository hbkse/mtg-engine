use crate::ids::TRIPLE_TRIAD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef,
};
use mtg_engine_core::target::ObjectFilter;

// Triple Triad: At the beginning of your upkeep, each player exiles the top card of their library. Until end of turn, you may play the card you own exiled this way and each other card exiled this way with lesser mana value than it without paying their mana costs.
pub fn card() -> CardDefinition {
    let exiled_this_way = || ObjectFilter::card_in_exile().among(Objects::named("exiled"));
    // The mana value of the card you own exiled this way (0 if you own
    // none: then "lesser than it" is below zero, which matches nothing).
    let yours = Amount::Aggregate {
        over: Objects::Matching(exiled_this_way().you_own()),
        what: Aggregate::GreatestManaValue,
    };
    CardDefinition::enchantment(TRIPLE_TRIAD, "Triple Triad", "{3}{R}{R}{R}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::EachPlayer,
                    count: Box::new(Amount::Fixed(1)),
                }).named("exiled"),
                Effect::MayPlay {
                    what: Objects::Matching(exiled_this_way().any_of(vec![
                        ObjectFilter::card_in_exile().you_own(),
                        ObjectFilter::card_in_exile()
                            .max_mana_value_amount(Amount::Plus(Box::new(yours), -1)),
                    ])),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: true,
                    cast_only: false,
                    terms: PlayTerms::default(),
                },
            ]),
        )
        .with_text("At the beginning of your upkeep, each player exiles the top card of their library. Until end of turn, you may play the card you own exiled this way and each other card exiled this way with lesser mana value than it without paying their mana costs."),
    )
}
