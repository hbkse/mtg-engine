use crate::helpers::*;
use crate::ids::ETCHED_MONSTROSITY;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Etched Monstrosity: This creature enters with five -1/-1 counters on it.
// {W}{U}{B}{R}{G}, Remove five -1/-1 counters from this creature: Target player draws three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ETCHED_MONSTROSITY,
        "Etched Monstrosity",
        "{5}",
        &["Phyrexian", "Golem"],
        10,
        10,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(5),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{W}{U}{B}{R}{G}"),
                Cost::RemoveCounters {
                    counter: CounterKind::MinusOneMinusOne,
                    count: 5,
                },
            ],
            vec![TargetSpec::player()],
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(3),
            },
        )
        .with_text("{W}{U}{B}{R}{G}, Remove five -1/-1 counters from this creature: Target player draws three cards."),
    )
}
