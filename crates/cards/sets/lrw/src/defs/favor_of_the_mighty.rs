use crate::ids::FAVOR_OF_THE_MIGHTY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Favor of the Mighty: Each creature with the greatest mana value has protection from each color.
pub fn card() -> CardDefinition {
    // Rule 202.3: an X in a mana cost is 0 on the battlefield.
    let greatest = Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::creature()),
        what: Aggregate::GreatestManaValue,
    };
    let every_color = Color::ALL
        .iter()
        .fold(ObjectFilter::in_zone(FilterZone::Any), |f, c| f.color(*c));
    CardDefinition::enchantment(FAVOR_OF_THE_MIGHTY, "Favor of the Mighty", "{1}{W}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Giant"])
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature().mana_value_amount(greatest),
            ability: Box::new(Ability::ProtectionFrom(every_color)),
        }))
}
