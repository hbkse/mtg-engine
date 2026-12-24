use crate::helpers::*;
use crate::ids::SYNTHESIS_POD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, Effect, Objects, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Synthesis Pod: ({U/P} can be paid with either {U} or 2 life.)
// {1}{U/P}, {T}, Exile a spell you control: Target opponent reveals cards from the top of their library until they reveal a card with mana value equal to 1 plus the exiled spell's mana value. Exile that card, then that player shuffles. You may cast that exiled card without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SYNTHESIS_POD, "Synthesis Pod", "{3}{U/P}")
.with_ability(Ability::activated(
    vec![mana("{1}{U/P}"), Cost::Tap, Cost::ExileMatching(ObjectFilter::spell().you_control())],
    vec![TargetSpec::opponent()],
    Effect::seq(vec![
        Effect::RevealUntil {
            player: PlayerRef::Target(0),
            filter: ObjectFilter::card_in_library().mana_value_amount(Amount::Plus(
                Box::new(Amount::Quantity { of: Objects::PermanentsPaidForCost, what: Quantity::ManaValue }),
                1,
            )),
            destination: CardDestination::Exile,
            rest: RestDestination::Stay,
            count: None,
            choose: None,
        }.named("found"),
        Effect::Shuffle { player: PlayerRef::Target(0) },
        Effect::may_cast(Objects::named("found"), true),
    ]),
).with_text("{1}{U/P}, {T}, Exile a spell you control: Target opponent reveals cards from the top of their library until they reveal a card with mana value equal to 1 plus the exiled spell's mana value. Exile that card, then that player shuffles. You may cast that exiled card without paying its mana cost."))
}
