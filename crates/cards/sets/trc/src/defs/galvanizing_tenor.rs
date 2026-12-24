use crate::ids::GALVANIZING_TENOR;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::TargetSpec;

// Galvanizing Tenor: Menace
// Battlefront — Whenever this creature attacks, goad up to X target creatures, where X is the number of opponents you attacked this turn. (Until your next turn, those creatures attack each combat if able and attack a player other than you if able.)
pub fn card() -> CardDefinition {
    // Rule 508.1b: the players themselves you declared attackers against, not
    // their planeswalkers or battles they protect.
    let opponents_attacked = Amount::CountPlayers {
        players: PlayerRef::EachOpponent,
        condition: Box::new(Condition::happened_this_turn(
            EventFilter::attacked(Who::You)
                .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::ThatPlayer)),
        )),
    };
    CardDefinition::creature(
        GALVANIZING_TENOR,
        "Galvanizing Tenor",
        "{3}{R}",
        &["Klingon", "Performer"],
        4,
        3,
    )
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature().up_to(opponents_attacked)],
            Effect::goad(Objects::EachTarget),
        )
        .with_text("Battlefront — Whenever this creature attacks, goad up to X target creatures, where X is the number of opponents you attacked this turn."),
    )
}
