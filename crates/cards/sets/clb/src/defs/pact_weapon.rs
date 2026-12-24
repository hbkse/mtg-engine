use crate::ids::PACT_WEAPON;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Pact Weapon: As long as this Equipment is attached to a creature, you don't lose the game for having 0 or less life.
// Whenever equipped creature attacks, draw a card and reveal it. The creature gets +X/+X until end of turn and you lose X life, where X is that card's mana value.
// Equip—Discard a card.
pub fn card() -> CardDefinition {
    // "That card's mana value".
    let x = || Amount::Aggregate {
        over: Objects::named("drawn"),
        what: Aggregate::TotalManaValue,
    };
    CardDefinition::artifact(PACT_WEAPON, "Pact Weapon", "{3}{B}")
    .with_subtypes(&["Equipment"])
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::Attached,
            filter: ObjectFilter::creature(),
        },
        StaticAbility::NoLossForZeroLife,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![],
            Effect::seq(vec![
                Effect::DrawAndReveal {
                    player: PlayerRef::Controller,
                }
                .named("drawn"),
                // The ruling: with the draw replaced, by one or more draws too,
                // X is 0 (rule 121.6c).
                Effect::Pump {
                    what: Objects::Triggering,
                    power: x(),
                    toughness: x(),
                },
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: x(),
                },
            ]),
        )
        .with_text("Whenever equipped creature attacks, draw a card and reveal it. The creature gets +X/+X until end of turn and you lose X life, where X is that card's mana value."),
    )
    // Rule 702.6a: an equip cost that isn't mana.
    .with_ability(Ability::equip_with(
        vec![Cost::DiscardCard],
        "Discard a card",
        false,
    ))
}
