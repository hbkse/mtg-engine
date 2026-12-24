use crate::ids::FELL_STINGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fell Stinger: Deathtouch
// Exploit (When this creature enters, you may sacrifice a creature.)
// When this creature exploits a creature, target player draws two cards and loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FELL_STINGER,
        "Fell Stinger",
        "{2}{B}",
        &["Zombie", "Scorpion"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::exploit())
    // Rule 702.110b.
    .with_ability(
        Ability::triggered(
            Trigger::exploits(ObjectFilter::creature()),
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(2),
                },
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(2),
                },
            ]),
        )
        .with_text("When this creature exploits a creature, target player draws two cards and loses 2 life."),
    )
}
