use crate::helpers::*;
use crate::ids::SPONTANEOUS_MUTATION;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Spontaneous Mutation: Flash
// Enchant creature
// Enchanted creature gets -X/-0, where X is the number of cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SPONTANEOUS_MUTATION,
        "Spontaneous Mutation",
        "{U}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Scaled(
            Box::new(count(ObjectFilter::card_in_graveyard().you_own())),
            -1,
        ),
        toughness: Amount::Fixed(0),
    }))
}
