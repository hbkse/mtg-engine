use crate::ids::JABARIS_INFLUENCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Jabari's Influence: Cast this spell only after combat.
// Gain control of target nonartifact, nonblack creature that attacked you this turn and put a -1/-0 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JABARIS_INFLUENCE, "Jabari's Influence", "{3}{W}{W}")
        .with_ability(Ability::CastOnly(Condition::Any(vec![
            Condition::DuringStep(Step::PostcombatMain),
            Condition::DuringStep(Step::End),
            Condition::DuringStep(Step::Cleanup),
        ])))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .not_type(CardType::Artifact)
                    .not_color(Color::Black)
                    .attacked_this_turn(),
            )],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::power_toughness(-1, 0),
                    count: Amount::Fixed(1),
                },
            ]),
        )
}
