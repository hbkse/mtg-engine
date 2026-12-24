use crate::ids::NIGHTKIN_AMBUSHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nightkin Ambusher: Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// When this creature enters, target player gets four rad counters.
// This creature can't be blocked as long as defending player has a rad counter.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTKIN_AMBUSHER,
        "Nightkin Ambusher",
        "{2}{U}{B}",
        &["Mutant", "Warrior"],
        4,
        4,
    )
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::rad_counters(PlayerRef::Target(0), 4),
        )
        .with_text("When this creature enters, target player gets four rad counters."),
    )
    .with_ability(Ability::as_long_as(
        // Two players: the defending player is the opponent.
        Condition::AmountAtLeast {
            amount: Amount::rad_counters(PlayerRef::EachOpponent),
            n: 1,
        },
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
}
