use crate::helpers::*;
use crate::ids::NIGHTHOWLER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{
    CardDefinition,
    CardType::{self, Creature},
};
use mtg_engine_core::target::ObjectFilter;

// Nighthowler: Bestow {2}{B}{B} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// This creature and enchanted creature each get +X/+X, where X is the number of creature cards in all graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NIGHTHOWLER, "Nighthowler", "{1}{B}{B}", &["Horror"], 0, 0)
        .also_type(CardType::Enchantment)
        .bestow("{2}{B}{B}")
        // Rule 702.103b: bestowed, it isn't a creature, so only the
        // enchanted creature gets the bonus.
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::creature().any_of(vec![
                ObjectFilter::creature().this(),
                ObjectFilter::attached(),
            ]),
            power: count(ObjectFilter::card_in_graveyard().with_type(Creature)),
            toughness: count(ObjectFilter::card_in_graveyard().with_type(Creature)),
        }))
}
