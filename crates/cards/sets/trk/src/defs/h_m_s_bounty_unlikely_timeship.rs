use crate::helpers::*;
use crate::ids::H_M_S_BOUNTY_UNLIKELY_TIMESHIP;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// H.M.S. Bounty, Unlikely Timeship: When H.M.S. Bounty enters, you may search your library for a Whale card, reveal it, put it into your hand, then shuffle.
// Station
// 8+ | Flying
// Whenever H.M.S. Bounty deals combat damage to a player, draw a card. If you control a Whale and haven't begun an extra turn this game, take an extra turn after this one.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        H_M_S_BOUNTY_UNLIKELY_TIMESHIP,
        "H.M.S. Bounty, Unlikely Timeship",
        "{4}{U}",
    )
    .legendary()
    .with_subtypes(&["Spacecraft"])
    .with_pt(3, 4)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library().subtype("Whale"),
                    1,
                    CardDestination::Hand,
                )),
            },
        )
        .with_text("When H.M.S. Bounty enters, you may search your library for a Whale card, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(Ability::station())
    .station_symbol(
        8,
        vec![
            Ability::Keyword(Keyword::Flying),
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    // Rule 500.7: an extra turn that was skipped never
                    // began (614.10).
                    Effect::when(
                        Condition::All(vec![
                            control_at_least(ObjectFilter::permanent().subtype("Whale"), 1),
                            Condition::Not(Box::new(Condition::began_extra_turn_this_game())),
                        ]),
                        Effect::ExtraTurn {
                            player: PlayerRef::Controller,
                            rules: vec![],
                        },
                    ),
                ]),
            )
            .with_text("Whenever H.M.S. Bounty deals combat damage to a player, draw a card. If you control a Whale and haven't begun an extra turn this game, take an extra turn after this one."),
        ],
        true,
    )
}
