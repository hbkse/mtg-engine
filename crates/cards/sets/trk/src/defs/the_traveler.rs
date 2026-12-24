use crate::ids::THE_TRAVELER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::target::ObjectFilter;

// The Traveler: Reach, vigilance
// Strange new worlds — The Traveler's power is equal to the number of differently named lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_TRAVELER, "The Traveler", "{G}{U}", &["Scout"], 0, 3)
        .legendary()
        .star_pt(true, false)
        .with_keywords(&[Keyword::Reach, Keyword::Vigilance])
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                    ),
                    what: Aggregate::DistinctNames,
                },
                toughness: Amount::Fixed(3),
            },
        ))
}
