use crate::helpers::*;
use crate::ids::WEDDING_RING;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wedding Ring: When this artifact enters, if it was cast, target opponent creates a token that's a copy of it.
// Whenever an opponent who controls an artifact named Wedding Ring draws a card during their turn, you draw a card.
// Whenever an opponent who controls an artifact named Wedding Ring gains life during their turn, you gain that much life.
pub fn card() -> CardDefinition {
    // "An opponent who controls an artifact named Wedding Ring ... during their
    // turn" (rule 603.2: part of the event; two players: not your turn).
    let during = |trigger| Trigger::While {
        trigger: Box::new(trigger),
        condition: Condition::All(vec![
            Condition::Not(Box::new(Condition::YourTurn)),
            one_exists(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .named("Wedding Ring")
                    .opponent_controls(),
            ),
        ]),
    };
    CardDefinition::artifact(WEDDING_RING, "Wedding Ring", "{2}{W}{W}")
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::WasCast,
                vec![TargetSpec::opponent()],
                Effect::CreateTokenCopies {
                    of: Objects::This,
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: Some(PlayerRef::Target(0)),
                    except: Default::default(),
                    tapped: false,
                    attached_to: None,
                },
            )
            .with_text("When this artifact enters, if it was cast, target opponent creates a token that's a copy of it."),
        )
        .with_ability(
            Ability::triggered(
                during(Trigger::draws(Who::Opponent, None)),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever an opponent who controls an artifact named Wedding Ring draws a card during their turn, you draw a card."),
        )
        .with_ability(
            Ability::triggered(
                during(Trigger::gains_life(Who::Opponent, false)),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::EventAmount,
                },
            )
            .with_text("Whenever an opponent who controls an artifact named Wedding Ring gains life during their turn, you gain that much life."),
        )
}
