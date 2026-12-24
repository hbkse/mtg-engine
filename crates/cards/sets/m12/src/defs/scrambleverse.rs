use crate::ids::SCRAMBLEVERSE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Scrambleverse: For each nonland permanent, choose a player at random. Then each player gains control of each permanent for which they were chosen. Untap those permanents.
pub fn card() -> CardDefinition {
    let chosen_for = |name: &'static str| {
        (
            Condition::All(vec![]),
            Effect::Call {
                name: name.into(),
                what: Objects::Matching(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::permanent().with(Predicate::Is(Objects::named(name))),
                    ObjectFilter::permanent().with(Predicate::Is(Objects::Affected)),
                ])),
            },
        )
    };
    let gains = |player: PlayerRef, name: &'static str| Effect::GainControl {
        what: Objects::named(name),
        player,
        until_end_of_turn: false,
    };
    CardDefinition::sorcery(SCRAMBLEVERSE, "Scrambleverse", "{6}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachObject {
                what: Objects::Matching(ObjectFilter::permanent().not_type(CardType::Land)),
                effect: Box::new(Effect::AtRandom(vec![
                    chosen_for("yours"),
                    chosen_for("theirs"),
                ])),
            },
            gains(PlayerRef::Controller, "yours"),
            gains(PlayerRef::EachOpponent, "theirs"),
            Effect::Untap(Objects::named("yours")),
            Effect::Untap(Objects::named("theirs")),
        ]),
    )
}
