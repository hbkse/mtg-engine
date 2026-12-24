use crate::helpers::*;
use crate::ids::THE_ONE_RING;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// The One Ring: Indestructible
// When The One Ring enters, if you cast it, you gain protection from everything until your next turn.
// At the beginning of your upkeep, you lose 1 life for each burden counter on The One Ring.
// {T}: Put a burden counter on The One Ring, then draw a card for each burden counter on The One Ring.
pub fn card() -> CardDefinition {
    let burden = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("burden")),
    };
    CardDefinition::artifact(THE_ONE_RING, "The One Ring", "{4}")
        .legendary()
        .with_keywords(&[Keyword::Indestructible])
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::WasCast,
                vec![],
                Effect::UntilYourNextTurn(Box::new(Effect::grant_player_abilities(vec![
                    Ability::Static(StaticAbility::you_have(Ability::ProtectionFrom(
                        ObjectFilter::in_zone(FilterZone::Any),
                    ))),
                ]))),
            )
            .with_text("When The One Ring enters, if you cast it, you gain protection from everything until your next turn."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: burden(),
                },
            )
            .with_text("At the beginning of your upkeep, you lose 1 life for each burden counter on The One Ring."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::seq(vec![
                    put_counters(Objects::This, named("burden"), 1),
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: burden(),
                    },
                ]),
            )
            .with_text("{T}: Put a burden counter on The One Ring, then draw a card for each burden counter on The One Ring."),
        )
}
