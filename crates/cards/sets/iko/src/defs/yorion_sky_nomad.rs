use crate::ids::YORION_SKY_NOMAD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mechanics::companion::CompanionCondition;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Yorion, Sky Nomad: Companion — Your starting deck contains at least twenty cards more than the minimum deck size. (If this card is your chosen companion, you may put it into your hand from outside the game for {3} as a sorcery.)
// Flying
// When Yorion enters, exile any number of other nonland permanents you own and control. Return those cards to the battlefield at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YORION_SKY_NOMAD,
        "Yorion, Sky Nomad",
        "{3}{W/U}{W/U}",
        &["Bird", "Serpent"],
        4,
        5,
    )
    .legendary()
    .with_ability(Ability::companion(
        CompanionCondition::MoreThanMinimumDeckSize(20),
    ))
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::choose_any_number(
                PlayerRef::Controller,
                ObjectFilter::permanent()
                    .not_type(CardType::Land)
                    .you_own()
                    .you_control()
                    .other(),
            ).named("chosen"),
            Effect::exile(Objects::named("chosen")).named("exiled"),
            // Rule 603.7c: the cards just exiled.
            Effect::delayed(
                DelayedAt::NextEndStep,
                Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            ),
        ]))
        .with_text("When Yorion enters, exile any number of other nonland permanents you own and control. Return those cards to the battlefield at the beginning of the next end step."),
    )
}
