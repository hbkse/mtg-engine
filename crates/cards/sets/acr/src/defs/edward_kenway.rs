use crate::helpers::*;
use crate::ids::EDWARD_KENWAY;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Edward Kenway: At the beginning of your end step, create a Treasure token for each tapped Assassin, Pirate, and/or Vehicle you control.
// Whenever a Vehicle you control deals combat damage to a player, look at the top card of that player's library, then exile it face down. You may play that card for as long as it remains exiled.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EDWARD_KENWAY, "Edward Kenway", "{2}{U}{B}{R}", &["Human", "Assassin", "Pirate"], 5, 5)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::You),
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("acr", token_ids::TREASURE),
                    count(
                        ObjectFilter::permanent()
                            .subtype("Assassin")
                            .subtype("Pirate")
                            .subtype("Vehicle")
                            .tapped(true)
                            .you_control(),
                    ),
                ),
            )
            .with_text("At the beginning of your end step, create a Treasure token for each tapped Assassin, Pirate, and/or Vehicle you control."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::permanent().subtype("Vehicle").you_control(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::ExileFaceDown(Objects::TopOfLibrary {
                        of: PlayerRef::Triggering,
                        count: Box::new(Amount::Fixed(1)),
                    })
                    .named("exiled"),
                    // Rule 406.3: it was looked at as it was exiled.
                    Effect::MayLookWhileExiled {
                        what: Objects::named("exiled"),
                        player: PlayerRef::Controller,
                    },
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::WhileExiled,
                        free: false,
                        cast_only: false,
                        terms: Default::default(),
                    },
                ]),
            )
            .with_text("Whenever a Vehicle you control deals combat damage to a player, look at the top card of that player's library, then exile it face down. You may play that card for as long as it remains exiled."),
        )
}
