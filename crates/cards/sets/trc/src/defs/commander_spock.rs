use crate::helpers::*;
use crate::ids::COMMANDER_SPOCK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Commander Spock: Strange new worlds — Whenever Commander Spock enters or attacks, reveal the top card of your library. You may cast that card without paying its mana cost if that spell's mana value is equal to or less than the number of differently named lands you control. If it's a land card, you may put it onto the battlefield tapped. If that card is still on top of your library, draw a card.
pub fn card() -> CardDefinition {
    let names = || Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        ),
        what: Aggregate::DistinctNames,
    };
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    // The revealed card, while it's still in the library (rule 400.7).
    let still_on_top = || {
        ObjectFilter::card_in_library()
            .top_of_library()
            .among(Objects::named("revealed"))
    };
    CardDefinition::creature(
        COMMANDER_SPOCK,
        "Commander Spock",
        "{2}{G}{W}{U}",
        &["Vulcan", "Human", "Scientist"],
        3,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::seq(vec![
                Effect::call("revealed", top()),
                Effect::Reveal(Objects::named("revealed")),
                // Rules 608.2g, 601.2b-c: the spell's mana value, not the card's.
                Effect::may_cast(Objects::named("revealed"), true).cast_mana_value_at_most(names()),
                Effect::when(
                    one_exists(still_on_top().with_type(CardType::Land)),
                    Effect::Optional {
                        effect: Box::new(Effect::PutOntoBattlefield {
                            what: Objects::named("revealed"),
                            owner_controls: false,
                            under: None,
                            attached_to: None,
                            tapped: true,
                            counters: vec![],
                        }),
                    },
                ),
                Effect::when(one_exists(still_on_top()), Effect::draw(1)),
            ]),
        )
        .with_text("Strange new worlds — Whenever Commander Spock enters or attacks, reveal the top card of your library. You may cast that card without paying its mana cost if that spell's mana value is equal to or less than the number of differently named lands you control. If it's a land card, you may put it onto the battlefield tapped. If that card is still on top of your library, draw a card."),
    )
}
