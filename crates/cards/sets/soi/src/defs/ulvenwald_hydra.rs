use crate::helpers::*;
use crate::ids::ULVENWALD_HYDRA;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Ulvenwald Hydra: Reach
// Ulvenwald Hydra's power and toughness are each equal to the number of lands you control.
// When this creature enters, you may search your library for a land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    let lands = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::creature(ULVENWALD_HYDRA, "Ulvenwald Hydra", "{4}{G}{G}", &["Hydra"], 0, 0)
        .star_pt(true, true)
        .with_keywords(&[Keyword::Reach])
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: lands(),
                toughness: lands(),
            },
        ))
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library().with_type(CardType::Land),
                    1,
                    CardDestination::BattlefieldTapped,
                )),
            })
            .with_text("When this creature enters, you may search your library for a land card, put it onto the battlefield tapped, then shuffle."),
        )
}
