use crate::helpers::*;
use crate::ids::QUINTORIUS_KAND;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, Effect, ManaProduce, Objects, PlayUntil, PlayerRef,
};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Quintorius Kand: Whenever you cast a spell from exile, Quintorius Kand deals 2 damage to each opponent and you gain 2 life.
// +1: Create a 3/2 red and white Spirit creature token.
// −3: Discover 4. (Exile cards from the top of your library until you exile a nonland card with mana value 4 or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
// −6: Exile any number of target cards from your graveyard. Add {R} for each card exiled this way. You may play those cards this turn.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(QUINTORIUS_KAND, "Quintorius Kand", "{3}{R}{W}", "Quintorius", 4)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::You,
                    ObjectFilter::spell().cast_from(FilterZone::Exile),
                ),
                vec![],
                Effect::seq(vec![damage_each_opponent(2), Effect::gain_life(2)]),
            )
            .with_text("Whenever you cast a spell from exile, Quintorius Kand deals 2 damage to each opponent and you gain 2 life."),
        )
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::create_tokens(token("lci", token_ids::SPIRIT_3_2_WHITE_RED), 1),
            )
            .with_text("+1: Create a 3/2 red and white Spirit creature token."),
        )
        .with_ability(
            Ability::loyalty(
                -3,
                vec![],
                Effect::discover(PlayerRef::Controller, Amount::Fixed(4)),
            )
            .with_text("−3: Discover 4."),
        )
        .with_ability(
            Ability::loyalty(
                -6,
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard().you_control()).any_number()],
                Effect::seq(vec![
                    Effect::exile(Objects::EachTarget).named("exiled"),
                    // Rule 608.2c: "those cards" and "each card exiled this way".
                    Effect::produce(ManaProduce::ChoiceCounted {
                        options: vec![ManaType::Red],
                        count: Amount::Aggregate {
                            over: Objects::named("exiled"),
                            what: Aggregate::Count,
                        },
                    }),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: false,
                        terms: Default::default(),
                    },
                ]),
            )
            .with_text("−6: Exile any number of target cards from your graveyard. Add {R} for each card exiled this way. You may play those cards this turn."),
        )
}
