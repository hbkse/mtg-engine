use crate::helpers::*;
use crate::ids::KOROK_LIBERATED_RAGE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};

// Korok, Liberated Rage: Battlefront — Whenever Korok attacks, creatures you control get +X/+X until end of turn, where X is the number of opponents you attacked this turn.
pub fn card() -> CardDefinition {
    // Rule 508.1b: the players themselves you declared attackers against, not
    // their planeswalkers or battles they protect.
    let opponents_attacked = || Amount::CountPlayers {
        players: PlayerRef::EachOpponent,
        condition: Box::new(Condition::happened_this_turn(
            EventFilter::attacked(Who::You)
                .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::ThatPlayer)),
        )),
    };
    CardDefinition::creature(
        KOROK_LIBERATED_RAGE,
        "Korok, Liberated Rage",
        "{3}{W}",
        &["Klingon", "Borg"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: opponents_attacked(),
                toughness: opponents_attacked(),
            },
        )
        .with_text("Battlefront — Whenever Korok attacks, creatures you control get +X/+X until end of turn, where X is the number of opponents you attacked this turn."),
    )
}
