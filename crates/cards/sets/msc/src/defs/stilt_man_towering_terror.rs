use crate::ids::STILT_MAN_TOWERING_TERROR;
use mtg_engine_core::ability::Keyword::Reach;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stilt-Man, Towering Terror: Reach
// Whenever one or more Villains you control deal combat damage to a player, gain control of target noncreature, nonland permanent that player controls until the end of your next turn. It gains "This permanent can't be sacrificed" until the end of your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STILT_MAN_TOWERING_TERROR,
        "Stilt-Man, Towering Terror",
        "{2}{R}",
        &["Human", "Rogue", "Villain"],
        4,
        2,
    )
    .legendary()
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for the damage dealt at the same time.
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(ObjectFilter::permanent().subtype("Villain").you_control()),
            ),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .not_type(CardType::Creature)
                    .not_type(CardType::Land)
                    .triggering_player_controls(),
            )],
            // Rule 611.2a: both last until the end of your next turn.
            Effect::UntilEndOfYourNextTurn(Box::new(Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::gain_ability(
                    Objects::Target(0),
                    // Rules 701.21a / 101.2.
                    Ability::Static(StaticAbility::Restriction {
                        filter: ObjectFilter::attached_self(),
                        restriction: Restriction::CantBeSacrificed,
                    }),
                ),
            ]))),
        )
        .with_text("Whenever one or more Villains you control deal combat damage to a player, gain control of target noncreature, nonland permanent that player controls until the end of your next turn. It gains \"This permanent can't be sacrificed\" until the end of your next turn."),
    )
}
