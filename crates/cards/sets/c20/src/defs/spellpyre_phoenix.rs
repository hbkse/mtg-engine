use crate::helpers::*;
use crate::ids::SPELLPYRE_PHOENIX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Spellpyre Phoenix: Flying
// When this creature enters, you may return target instant or sorcery card with a cycling ability from your graveyard to your hand.
// At the beginning of each end step, if you cycled two or more cards this turn, return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPELLPYRE_PHOENIX, "Spellpyre Phoenix", "{3}{R}{R}", &["Phoenix"], 4, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    instant_or_sorcery_in_your_graveyard()
                        .with_keyword_ability(KeywordAbility::Cycling, true),
                )],
                Effect::Optional {
                    effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
                },
            )
            .with_text("When this creature enters, you may return target instant or sorcery card with a cycling ability from your graveyard to your hand."),
        )
        .with_ability(
            // Rule 603.4: an intervening "if", checked as it triggers and
            // resolves; the whole turn counts.
            Ability::triggered_from_graveyard(
                Trigger::step_begins(Step::End, Who::Any),
                Some(Condition::AmountAtLeast {
                    amount: Amount::count_this_turn(EventFilter::new(EventKind::Cycled).by(Who::You)),
                    n: 2,
                }),
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("At the beginning of each end step, if you cycled two or more cards this turn, return this card from your graveyard to your hand."),
        )
}
