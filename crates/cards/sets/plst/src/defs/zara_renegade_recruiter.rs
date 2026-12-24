use crate::ids::ZARA_RENEGADE_RECRUITER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Zara, Renegade Recruiter: Flying
// Whenever Zara attacks, look at defending player's hand. You may put a creature card from it onto the battlefield under your control tapped and attacking that player or a planeswalker they control. Return that creature to its owner's hand at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZARA_RENEGADE_RECRUITER, "Zara, Renegade Recruiter", "{3}{U}{R}", &["Human", "Pirate"], 4, 3)
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::look_at_hand(ControllerFilter::DefendingPlayer),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::DefendingPlayer),
                filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
                min: 0,
                max: 1,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("chosen"),
            Effect::PutOntoBattlefield {
                what: Objects::named("chosen"),
                owner_controls: false,
                tapped: true,
                counters: vec![],
                under: Some(PlayerRef::Controller),
                attached_to: None,
            }
            .named("entered"),
            // Rule 508.4: its controller chooses which it attacks.
            Effect::PutIntoCombatAttackingPlayerOrPlaneswalker {
                what: Objects::named("entered"),
                player: PlayerRef::DefendingPlayer,
            },
            // Rule 603.7c: the creature is fixed when the delayed ability is
            // created.
            Effect::Delayed {
                at: DelayedAt::NextEndStep,
                effect: Box::new(Effect::ReturnToHand(Objects::named("entered"))),
                targets: vec![],
                this_turn: false,
            },
        ]))
        .with_text("Whenever Zara attacks, look at defending player's hand. You may put a creature card from it onto the battlefield under your control tapped and attacking that player or a planeswalker they control. Return that creature to its owner's hand at the beginning of the next end step."),
    )
}
