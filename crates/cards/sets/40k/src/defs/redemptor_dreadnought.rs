use crate::helpers::*;
use crate::ids::REDEMPTOR_DREADNOUGHT;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};

// Redemptor Dreadnought: Fallen Warrior — As an additional cost to cast this spell, you may exile a creature card from your graveyard.
// Trample
// Plasma Incinerator — Whenever this creature attacks, if a card is exiled with it, it gets +X/+X until end of turn, where X is the power of the exiled card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REDEMPTOR_DREADNOUGHT,
        "Redemptor Dreadnought",
        "{5}",
        &["Astartes", "Dreadnought"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    // Rule 607.2q: the card exiled paying this cost is exiled with it.
    .with_ability(Ability::OptionalAdditionalCost(Cost::ExileMatching(
        creature_card_in_your_graveyard(),
    )))
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::AmountAtLeast {
                amount: exiled(Aggregate::Count),
                n: 1,
            },
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: exiled(Aggregate::TotalPower),
                toughness: exiled(Aggregate::TotalPower),
            },
        )
        .with_text("Plasma Incinerator — Whenever this creature attacks, if a card is exiled with it, it gets +X/+X until end of turn, where X is the power of the exiled card."),
    )
}

fn exiled(what: Aggregate) -> Amount {
    Amount::Aggregate {
        over: Objects::ExiledWithThis,
        what,
    }
}
