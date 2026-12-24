use crate::helpers::*;
use crate::ids::JARAD_GOLGARI_LICH_LORD;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, Together};

// Jarad, Golgari Lich Lord: Jarad gets +1/+1 for each creature card in your graveyard.
// {1}{B}{G}, Sacrifice another creature: Each opponent loses life equal to the sacrificed creature's power.
// Sacrifice a Swamp and a Forest: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    let swamp = || ObjectFilter::permanent().subtype("Swamp").you_control();
    let forest = || ObjectFilter::permanent().subtype("Forest").you_control();
    CardDefinition::creature(
        JARAD_GOLGARI_LICH_LORD,
        "Jarad, Golgari Lich Lord",
        "{B}{B}{G}{G}",
        &["Zombie", "Elf"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(creature_card_in_your_graveyard()),
        toughness: count(creature_card_in_your_graveyard()),
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}{G}"),
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![],
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                // Rule 608.2h: its power as it last existed.
                amount: Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("{1}{B}{G}, Sacrifice another creature: Each opponent loses life equal to the sacrificed creature's power."),
    )
    .with_ability(graveyard_ability(
        vec![Cost::sacrifice_permanents(
            ObjectFilter::permanent().you_control().any_of(vec![swamp(), forest()]),
            2,
            vec![Together::EachMatchesADifferent(vec![swamp(), forest()])],
        )],
        Effect::ReturnToHand(Objects::This),
        None,
        "Sacrifice a Swamp and a Forest: Return this card from your graveyard to your hand.",
    ))
}
