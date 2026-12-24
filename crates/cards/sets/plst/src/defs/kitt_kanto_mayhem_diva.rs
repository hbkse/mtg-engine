use crate::helpers::*;
use crate::ids::KITT_KANTO_MAYHEM_DIVA;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Kitt Kanto, Mayhem Diva: When Kitt Kanto enters, create a 1/1 green and white Citizen creature token.
// At the beginning of combat on each player's turn, you may tap two untapped creatures you control. When you do, target creature that player controls gets +2/+2 and gains trample until end of turn. Goad that creature. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(KITT_KANTO_MAYHEM_DIVA, "Kitt Kanto, Mayhem Diva", "{1}{R}{G}{W}", &["Cat", "Bard", "Druid"], 3, 3)
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("snc", token_ids::CITIZEN_1_1_WHITE_GREEN), 1))
                .with_text("When Kitt Kanto enters, create a 1/1 green and white Citizen creature token."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::Any),
                vec![],
                Effect::if_you_tap(
                    ObjectFilter::creature(),
                    2,
                    // Rule 603.12: "when you do".
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(ObjectFilter::creature().triggering_player_controls())],
                        effect: Box::new(Effect::seq(vec![
                            Effect::pump(0, 2, 2),
                            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                            Effect::goad(Objects::Target(0)),
                        ])),
                    },
                ),
            )
            .with_text("At the beginning of combat on each player's turn, you may tap two untapped creatures you control. When you do, target creature that player controls gets +2/+2 and gains trample until end of turn. Goad that creature."),
        )
}
