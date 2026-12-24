use crate::helpers::*;
use crate::ids::AJANI_INSPIRING_LEADER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Ajani, Inspiring Leader: +2: You gain 2 life. Put two +1/+1 counters on up to one target creature.
// −3: Exile target creature. Its controller gains 2 life.
// −10: Creatures you control gain flying and double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        AJANI_INSPIRING_LEADER,
        "Ajani, Inspiring Leader",
        "{4}{W}{W}",
        "Ajani",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![TargetSpec::creature().optional()],
            Effect::seq(vec![Effect::gain_life(2), plus_one(Objects::Target(0), 2)]),
        )
        .with_text("+2: You gain 2 life. Put two +1/+1 counters on up to one target creature."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::GainLife {
                    player: PlayerRef::ControllerOfTarget(0),
                    amount: Amount::Fixed(2),
                },
            ]),
        )
        .with_text("−3: Exile target creature. Its controller gains 2 life."),
    )
    .with_ability(
        Ability::loyalty(
            -10,
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Flying),
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control()),
                    Keyword::DoubleStrike,
                ),
            ]),
        )
        .with_text("−10: Creatures you control gain flying and double strike until end of turn."),
    )
}
