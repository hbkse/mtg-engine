use crate::helpers::*;
use crate::ids::MARTOK_HERO_OF_THE_EMPIRE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::TargetSpec;

// Martok, Hero of the Empire: Battlefront — Whenever you attack, put a +1/+1 counter on each of up to X target creatures you control, where X is the number of opponents you attacked this turn.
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
        MARTOK_HERO_OF_THE_EMPIRE,
        "Martok, Hero of the Empire",
        "{2}{W}",
        &["Klingon", "Warrior"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![TargetSpec::creature().you_control().up_to(opponents_attacked)],
            plus_one_counter_on(Objects::EachTarget),
        )
        .with_text("Battlefront — Whenever you attack, put a +1/+1 counter on each of up to X target creatures you control, where X is the number of opponents you attacked this turn."),
    )
}
