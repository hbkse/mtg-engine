use crate::helpers::*;
use crate::ids::THE_SEVENTH_DOCTOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// The Seventh Doctor: Whenever The Seventh Doctor attacks, choose a card in your hand. Defending player guesses whether that card's mana value is greater than the number of artifacts you control. If they guessed wrong, you may cast it without paying its mana cost. If you don't cast a spell this way, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_SEVENTH_DOCTOR, "The Seventh Doctor", "{3}{W}{U}", &["Time Lord", "Doctor"], 3, 6)
        .legendary()
        .with_ability(
            Ability::when_attacks(Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_hand().you_control(),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                // With no card in hand there is nothing to guess about.
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("chosen"),
                        filter: ObjectFilter::card_in_hand(),
                    },
                    Effect::guesses(
                        PlayerRef::DefendingPlayer,
                        Condition::Matches {
                            what: Objects::named("chosen"),
                            filter: ObjectFilter::card_in_hand().except(
                                ObjectFilter::in_zone(FilterZone::Any)
                                    .max_mana_value_amount(artifacts_you_control()),
                            ),
                        },
                        Effect::may_cast(Objects::named("chosen"), true).named("cast"),
                        Effect::seq(vec![]),
                    ),
                ),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::named("cast"),
                        n: 0,
                    },
                    Effect::investigate(),
                ),
            ]))
            .with_text("Whenever The Seventh Doctor attacks, choose a card in your hand. Defending player guesses whether that card's mana value is greater than the number of artifacts you control. If they guessed wrong, you may cast it without paying its mana cost. If you don't cast a spell this way, investigate."),
        )
}
