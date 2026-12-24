use crate::helpers::*;
use crate::ids::BRONZE_HORSE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Bronze Horse: Trample
// As long as you control another creature, prevent all damage that would be dealt to this creature by spells that target it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRONZE_HORSE, "Bronze Horse", "{7}", &["Horse"], 4, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::as_long_as(
            one_exists(ObjectFilter::creature().you_control().other()),
            StaticAbility::Prevent {
                then: None,
                combat: None,
                to: Some(ObjectFilter::attached_self()),
                from: Some(ObjectFilter::spell().targeting(ObjectFilter::attached_self())),
                to_player: None,
                amount: Default::default(),
            },
        ))
}
