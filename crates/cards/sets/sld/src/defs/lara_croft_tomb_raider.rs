use crate::helpers::*;
use crate::ids::LARA_CROFT_TOMB_RAIDER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Lara Croft, Tomb Raider: First strike, reach
// Whenever Lara Croft attacks, exile up to one target legendary artifact card or legendary land card from a graveyard and put a discovery counter on it. You may play a card from exile with a discovery counter on it this turn.
// Raid — At end of combat on your turn, if you attacked this turn, create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LARA_CROFT_TOMB_RAIDER, "Lara Croft, Tomb Raider", "{G}{U}{R}", &["Human", "Ranger"], 3, 4)
        .legendary()
        .with_keywords(&[Keyword::FirstStrike, Keyword::Reach])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .any_type(&[CardType::Artifact, CardType::Land])
                        .supertype(Supertype::Legendary),
                )
                .optional()],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    put_counters(Objects::named("exiled"), named("discovery"), 1),
                    // Any one card with such a counter, whatever put it
                    // there and whenever.
                    Effect::MayPlay {
                        what: Objects::Matching(
                            ObjectFilter::card_in_exile().with_counter(named("discovery")),
                        ),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: false,
                        terms: PlayTerms {
                            up_to: Some(1),
                            ..Default::default()
                        },
                    },
                ]),
            )
            .with_text("Whenever Lara Croft attacks, exile up to one target legendary artifact card or legendary land card from a graveyard and put a discovery counter on it. You may play a card from exile with a discovery counter on it this turn."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::EndOfCombat, Who::You),
                Condition::you_attacked_this_turn(),
                vec![],
                Effect::create_tokens(token("snc", token_ids::TREASURE), 1),
            )
            .with_text("Raid — At end of combat on your turn, if you attacked this turn, create a Treasure token."),
        )
}
