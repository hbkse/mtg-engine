use crate::helpers::*;
use crate::ids::GRIZZLED_ANGLER_GRISLY_ANGLERFISH;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Grizzled Angler: {T}: Mill two cards. Then if there is a colorless creature card in your graveyard, transform this creature. (To mill two cards, put the top two cards of your library into your graveyard.)
// // Grisly Anglerfish: {6}: Creatures your opponents control attack this turn if able.
pub fn card() -> CardDefinition {
    let anglerfish = CardDefinition::creature(
        GRIZZLED_ANGLER_GRISLY_ANGLERFISH,
        "Grisly Anglerfish",
        "",
        &["Eldrazi", "Fish"],
        4,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{6}")],
            vec![],
            // Rules 508.1d / 611.2c: a requirement for the turn, so it also
            // covers creatures they get later.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::creature().opponent_controls(),
                restriction: Restriction::attacks_this_turn_if_able(),
            })]),
        )
        .with_text("{6}: Creatures your opponents control attack this turn if able."),
    );
    CardDefinition::creature(
        GRIZZLED_ANGLER_GRISLY_ANGLERFISH,
        "Grizzled Angler",
        "{2}{U}",
        &["Human"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(2),
                },
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(
                            ObjectFilter::card_in_graveyard()
                                .you_own()
                                .with_type(CardType::Creature)
                                .with(Predicate::Not(Box::new(Predicate::Color(vec![
                                    Color::White,
                                    Color::Blue,
                                    Color::Black,
                                    Color::Red,
                                    Color::Green,
                                ])))),
                        ),
                        n: 1,
                    },
                    Effect::Transform(Objects::This),
                ),
            ]),
        )
        .with_text("{T}: Mill two cards. Then if there is a colorless creature card in your graveyard, transform this creature."),
    )
    .with_back_face(anglerfish)
}
