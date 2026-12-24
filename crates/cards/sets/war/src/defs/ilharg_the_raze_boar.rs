use crate::helpers::*;
use crate::ids::ILHARG_THE_RAZE_BOAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Ilharg, the Raze-Boar: Trample
// Whenever Ilharg attacks, you may put a creature card from your hand onto the battlefield tapped and attacking. Return that creature to your hand at the beginning of the next end step.
// When Ilharg dies or is put into exile from the battlefield, you may put it into its owner's library third from the top.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ILHARG_THE_RAZE_BOAR, "Ilharg, the Raze-Boar", "{3}{R}{R}", &["Boar", "God"], 6, 6).legendary()
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::when_attacks(Effect::seq(vec![
                Effect::ChooseObjects {
                    add_to_chosen: false,
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_hand()
                        .you_own()
                        .with_type(CardType::Creature),
                    count: Amount::Fixed(1),
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }.named("chosen"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: false,
                    tapped: true,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                }.named("entered"),
                // Rule 603.7c: the creature is fixed when the delayed
                // ability is created.
                Effect::Delayed {
                    at: DelayedAt::NextEndStep,
                    effect: Box::new(Effect::ReturnToHand(Objects::named("entered"))),
                    targets: vec![],
                    this_turn: false,
                },
                Effect::PutIntoCombatAttacking(Objects::named("entered")),
            ]))
            .with_text("Whenever Ilharg attacks, you may put a creature card from your hand onto the battlefield tapped and attacking. Return that creature to your hand at the beginning of the next end step."),
        )
        .with_ability(god_eternal_return(
            "When Ilharg dies or is put into exile from the battlefield, you may put it into its owner's library third from the top.",
        ))
}
