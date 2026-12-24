use crate::helpers::*;
use crate::ids::GOLGARI_GRAVE_TROLL;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Golgari Grave-Troll: This creature enters with a +1/+1 counter on it for each creature card in your graveyard.
// {1}, Remove a +1/+1 counter from this creature: Regenerate this creature.
// Dredge 6 (If you would draw a card, you may mill six cards instead. If you do, return this card from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLGARI_GRAVE_TROLL,
        "Golgari Grave-Troll",
        "{4}{G}",
        &["Troll", "Skeleton"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: count(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Creature),
        ),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::RemoveCounters {
                    counter: CounterKind::PlusOnePlusOne,
                    count: 1,
                },
            ],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{1}, Remove a +1/+1 counter from this creature: Regenerate this creature."),
    )
    .with_ability(Ability::dredge(6))
}
