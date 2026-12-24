use crate::helpers::*;
use crate::ids::KAITO_SHIZUKI;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Kaito Shizuki: At the beginning of your end step, if Kaito entered this turn, he phases out.
// +1: Draw a card. Then discard a card unless you attacked this turn.
// −2: Create a 1/1 blue Ninja creature token with "This token can't be blocked."
// −7: You get an emblem with "Whenever a creature you control deals combat damage to a player, search your library for a blue or black creature card, put it onto the battlefield, then shuffle."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(KAITO_SHIZUKI, "Kaito Shizuki", "{1}{U}{B}", "Kaito", 3)
        .legendary()
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::attached_self().entered_zone_this_turn(),
                },
                vec![],
                Effect::phase_out(Objects::This),
            )
            .with_text("At the beginning of your end step, if Kaito entered this turn, he phases out."),
        )
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::when(
                        Condition::Not(Box::new(Condition::you_attacked_this_turn())),
                        discard(1),
                    ),
                ]),
            )
            .with_text("+1: Draw a card. Then discard a card unless you attacked this turn."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![],
                Effect::create_tokens(token("neo", token_ids::NINJA_1_1_BLUE), 1),
            )
            .with_text("−2: Create a 1/1 blue Ninja creature token with \"This token can't be blocked.\""),
        )
        .with_ability(
            Ability::loyalty(
                -7,
                vec![],
                Effect::CreateEmblem {
                    player: PlayerRef::Controller,
                    abilities: vec![Ability::triggered(
                        Trigger::deals_damage(
                            creatures_you_control(),
                            Some(true),
                            DamageRecipient::Player(Who::Any),
                        ),
                        vec![],
                        Effect::search_library(
                            ObjectFilter::card_in_library()
                                .with_type(CardType::Creature)
                                .color(Color::Blue)
                                .color(Color::Black),
                            1,
                            CardDestination::Battlefield,
                        ),
                    )
                    .with_text("Whenever a creature you control deals combat damage to a player, search your library for a blue or black creature card, put it onto the battlefield, then shuffle.")],
                },
            )
            .with_text("−7: You get an emblem with \"Whenever a creature you control deals combat damage to a player, search your library for a blue or black creature card, put it onto the battlefield, then shuffle.\""),
        )
}
