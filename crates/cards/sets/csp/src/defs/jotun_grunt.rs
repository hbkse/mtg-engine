use crate::ids::JOTUN_GRUNT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Jötun Grunt: Cumulative upkeep—Put two cards from a single graveyard on the bottom of their owner's library. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
pub fn card() -> CardDefinition {
    // Rules 404.1 / 108.3: the pairs of cards the graveyards hold (two
    // players: each graveyard's cards, halved and rounded down).
    let half = |gy: ObjectFilter| Amount::Half {
        of: Box::new(Amount::Aggregate {
            over: Objects::Matching(gy),
            what: Aggregate::Count,
        }),
        round_up: false,
    };
    let mine = half(ObjectFilter::card_in_graveyard().you_own());
    let theirs = half(ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::Opponent));
    CardDefinition::creature(JOTUN_GRUNT, "Jötun Grunt", "{1}{W}", &["Giant", "Soldier"], 4, 4)
        .with_ability(Ability::cumulative_upkeep_with(
            // Rule 702.24a: once for each age counter, each time two cards
            // sharing an owner; rule 118.3: payable only while there are
            // that many pairs (mine - (age - theirs) >= 0).
            ResolutionCost::Perform {
                effect: Box::new(Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::ThatPlayer,
                        filter: ObjectFilter::card_in_graveyard(),
                        count: Amount::Fixed(2),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: false,
                        together: vec![Together::SameOwner],
                    }.named("chosen"),
                    Effect::PutIntoLibrary {
                        what: Objects::named("chosen"),
                        position: LibraryPosition::BottomArrangedByOwner,
                    },
                ])),
                payable: Some(Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(mine),
                        Box::new(Amount::Minus(Box::new(Amount::age_counters()), Box::new(theirs))),
                    ),
                    n: 0,
                }),
            },
            "Cumulative upkeep—Put two cards from a single graveyard on the bottom of their owner's library.",
        ))
}
