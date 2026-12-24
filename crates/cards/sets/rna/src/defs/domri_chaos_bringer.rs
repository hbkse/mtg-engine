use crate::helpers::*;
use crate::ids::DOMRI_CHAOS_BRINGER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, ManaProduce, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::{ManaRider, ManaType};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Domri, Chaos Bringer: +1: Add {R} or {G}. If that mana is spent on a creature spell, it gains riot. (It enters with your choice of a +1/+1 counter or haste.)
// −3: Look at the top four cards of your library. You may reveal up to two creature cards from among them and put them into your hand. Put the rest on the bottom of your library in a random order.
// −8: You get an emblem with "At the beginning of each end step, create a 4/4 red and green Beast creature token with trample."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        DOMRI_CHAOS_BRINGER,
        "Domri, Chaos Bringer",
        "{2}{R}{G}",
        "Domri",
        5,
    )
    .legendary()
    .with_ability(
        // Rules 605.1a / 606: a loyalty ability isn't a mana ability; the
        // color is chosen as it resolves (608.2d). Rule 106.6: the spell
        // it's spent on gains riot, carried to its permanent (400.7a).
        Ability::loyalty(
            1,
            vec![],
            Effect::ProduceMana {
                mana: ManaProduce::Choice {
                    options: vec![ManaType::Red, ManaType::Green],
                    count: 1,
                },
                restriction: None,
                rider: Some(ManaRider::SpellGainsAbility {
                    spells: ObjectFilter::spell().with_type(CardType::Creature),
                    ability: Box::new(Ability::riot()),
                }),
                persistent: false,
            },
        )
        .with_text("+1: Add {R} or {G}. If that mana is spent on a creature spell, it gains riot."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                min: 0,
                max: 2,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("−3: Look at the top four cards of your library. You may reveal up to two creature cards from among them and put them into your hand. Put the rest on the bottom of your library in a random order."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::triggered(
                    Trigger::step_begins(Step::End, Who::Any),
                    vec![],
                    Effect::create_tokens(token("rna", token_ids::BEAST_4_4_RED_GREEN), 1),
                )
                .with_text("At the beginning of each end step, create a 4/4 red and green Beast creature token with trample.")],
            },
        )
        .with_text("−8: You get an emblem with \"At the beginning of each end step, create a 4/4 red and green Beast creature token with trample.\""),
    )
}
