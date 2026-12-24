use crate::helpers::*;
use crate::ids::DEATHS_APPROACH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Death's Approach: Enchant creature
// Enchanted creature gets -X/-X, where X is the number of creature cards in its controller's graveyard.
pub fn card() -> CardDefinition {
    let creature_cards = Amount::Scaled(
        Box::new(count(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Creature)
                .controlled_by_controller_of_attached(),
        )),
        -1,
    );
    CardDefinition::aura(
        DEATHS_APPROACH,
        "Death's Approach",
        "{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: creature_cards.clone(),
        toughness: creature_cards,
    }))
}
