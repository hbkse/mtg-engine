use crate::ids::HEADLINER_SCARLETT;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Headliner Scarlett: Haste
// When Headliner Scarlett enters, creatures target player controls can't block this turn.
// At the beginning of your upkeep, exile the top card of your library face down. You may look at and play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HEADLINER_SCARLETT, "Headliner Scarlett", "{3}{R}", &["Human", "Warlock"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::player()],
                // Rule 611.2c: a rule for the rest of the turn, so it covers
                // creatures that arrive later.
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                    filter: ObjectFilter::creature().controlled_by_target(0),
                    restriction: Restriction::CantBlock,
                })]),
            )
            .with_text("When Headliner Scarlett enters, creatures target player controls can't block this turn."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::ExileFaceDown(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(1)),
                    })
                    .named("exiled"),
                    // Rule 406.3b: whoever may play it may look at it.
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: false,
                        terms: PlayTerms::default(),
                    },
                ]),
            )
            .with_text("At the beginning of your upkeep, exile the top card of your library face down. You may look at and play that card this turn."),
        )
}
