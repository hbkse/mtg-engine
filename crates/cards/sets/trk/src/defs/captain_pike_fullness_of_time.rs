use crate::ids::CAPTAIN_PIKE_FULLNESS_OF_TIME;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::target::ObjectFilter;

// Captain Pike, Fullness of Time: Strange new worlds — Captain Pike's power and toughness are each equal to the number of differently named lands you control.
// You may look at the top card of your library any time.
// You may play lands from the top of your library.
pub fn card() -> CardDefinition {
    let names = || Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        ),
        what: Aggregate::DistinctNames,
    };
    let top = ObjectFilter::card_in_library()
        .you_control()
        .top_of_library()
        .with_type(CardType::Land);
    CardDefinition::creature(
        CAPTAIN_PIKE_FULLNESS_OF_TIME,
        "Captain Pike, Fullness of Time",
        "{1}{G}{G}",
        &["Human", "Officer", "Scout"],
        0,
        0,
    )
    .legendary()
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: names(),
            toughness: names(),
        },
    ))
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    // Rule 305.1: playing lands from the top of the library.
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: top,
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
}
