use crate::helpers::*;
use crate::ids::LUMBERING_WORLDWAGON;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Lumbering Worldwagon: This Vehicle's power is equal to the number of lands you control.
// Whenever this Vehicle enters or attacks, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
// Crew 4
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LUMBERING_WORLDWAGON, "Lumbering Worldwagon", "{2}{G}")
        .with_subtypes(&["Vehicle"])
        .with_pt(0, 4)
        .star_pt(true, false)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
                toughness: Amount::Fixed(4),
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![],
                Effect::Optional {
                    effect: Box::new(search_basic_lands(1, CardDestination::BattlefieldTapped)),
                },
            )
            .with_text("Whenever this Vehicle enters or attacks, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
        )
        .with_ability(Ability::crew(4))
}
