use crate::helpers::*;
use crate::ids::EARTHQUAKE_DRAGON;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Earthquake Dragon: This spell costs {X} less to cast, where X is the total mana value of Dragons you control.
// Flying, trample
// {2}{G}, Sacrifice a land: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EARTHQUAKE_DRAGON,
        "Earthquake Dragon",
        "{14}{G}",
        &["Elemental", "Dragon"],
        10,
        10,
    )
    .with_ability(Ability::CostsLessBy(Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::permanent().subtype("Dragon").you_control()),
        what: Aggregate::TotalManaValue,
    }))
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(graveyard_ability(
        vec![
            mana("{2}{G}"),
            Cost::SacrificeMatching(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            ),
        ],
        Effect::ReturnToHand(Objects::This),
        None,
        "{2}{G}, Sacrifice a land: Return this card from your graveyard to your hand.",
    ))
}
