use crate::helpers::*;
use crate::ids::SPOILS_OF_WAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Spoils of War: X is the number of artifact and/or creature cards in an opponent's graveyard as you cast this spell.
// Distribute X +1/+1 counters among any number of target creatures.
pub fn card() -> CardDefinition {
    let cards = || {
        count(
            ObjectFilter::card_in_graveyard()
                .any_type(&[CardType::Artifact, CardType::Creature])
                .owned_by(ControllerFilter::Opponent),
        )
    };
    CardDefinition::sorcery(SPOILS_OF_WAR, "Spoils of War", "{X}{B}")
        .with_ability(
            // Rule 107.3c: no other X can be announced.
            Ability::CastOnly(Condition::XIs(Box::new(cards()))),
        )
        .spell(
            // Rule 601.2d: divided as it's cast.
            vec![TargetSpec::creature().divided_amount(cards())],
            Effect::PutCounters {
                on: Objects::EachTarget,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Listings,
            },
        )
}
