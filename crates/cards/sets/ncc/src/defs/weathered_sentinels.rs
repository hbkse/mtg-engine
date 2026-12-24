use crate::helpers::*;
use crate::ids::WEATHERED_SENTINELS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::ObjectFilter;

// Weathered Sentinels: Defender, vigilance, reach, trample
// This creature can attack players who attacked you during their last turn as though it didn't have defender.
// Whenever this creature attacks, it gets +3/+3 and gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WEATHERED_SENTINELS, "Weathered Sentinels", "{3}", &["Wall"], 2, 5)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Defender, Keyword::Vigilance, Keyword::Reach, Keyword::Trample])
        .with_ability(Ability::Static(StaticAbility::AttackPlayersAsThoughNoDefender {
            filter: ObjectFilter::attached_self(),
            // "You" is the player who would be attacked, whose opponent is
            // this creature's controller.
            players: Condition::Happened {
                event: EventFilter::new(EventKind::Attacked)
                    .by(Who::You)
                    .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::EachOpponent)),
                window: Window::YourLastTurn,
            },
        }))
        .with_ability(
            Ability::when_attacks(Effect::seq(vec![
                Effect::pump_self(3, 3),
                Effect::gain_keyword(Objects::This, Keyword::Indestructible),
            ]))
            .with_text("Whenever this creature attacks, it gets +3/+3 and gains indestructible until end of turn."),
        )
}
