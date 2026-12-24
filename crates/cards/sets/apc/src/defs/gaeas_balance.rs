use crate::helpers::*;
use crate::ids::GAEAS_BALANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gaea's Balance: As an additional cost to cast this spell, sacrifice five lands.
// Search your library for a land card of each basic land type, put those cards onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GAEAS_BALANCE, "Gaea's Balance", "{3}{G}")
        .with_ability(Ability::AdditionalCost(Cost::sacrifice_permanents(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
            5,
            vec![],
        )))
        .spell(
            vec![],
            // Rule 701.23b (rulings): any or all of them may be left unfound;
            // each card found is for a different type.
            Effect::search_library_for_each(
                each_basic_land_type()
                    .into_iter()
                    .map(|kind| {
                        ObjectFilter::card_in_library()
                            .with_type(CardType::Land)
                            .with(Predicate::AnyOf(vec![kind]))
                    })
                    .collect(),
                CardDestination::Battlefield,
            ),
        )
}
