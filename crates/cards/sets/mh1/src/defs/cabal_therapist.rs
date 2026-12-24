use crate::ids::CABAL_THERAPIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Cabal Therapist: Menace
// At the beginning of your first main phase, you may sacrifice a creature. When you do, choose a nonland card name, then target player reveals their hand and discards all cards with that name.
pub fn card() -> CardDefinition {
    let hand = || ObjectFilter::card_in_hand().controlled_by_target(0);
    CardDefinition::creature(CABAL_THERAPIST, "Cabal Therapist", "{B}", &["Horror"], 1, 1)
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::PrecombatMain, Who::You),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::creature(),
                    },
                    // Rule 603.12: a reflexive trigger. The name is chosen as it resolves.
                    then: Some(Box::new(Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::player()],
                        effect: Box::new(Effect::seq(vec![
                            Effect::ChooseCardName(EnterChoiceKind::NonlandCardName),
                            Effect::Reveal(Objects::Matching(hand())),
                            Effect::DiscardObjects(Objects::Matching(hand().chosen_name())),
                        ])),
                    })),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of your first main phase, you may sacrifice a creature. When you do, choose a nonland card name, then target player reveals their hand and discards all cards with that name."),
        )
}
