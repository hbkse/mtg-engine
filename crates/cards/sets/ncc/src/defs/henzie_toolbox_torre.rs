use crate::helpers::*;
use crate::ids::HENZIE_TOOLBOX_TORRE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Henzie "Toolbox" Torre: Each creature spell you cast with mana value 4 or greater has blitz. The blitz cost is equal to its mana cost. (You may choose to cast that spell for its blitz cost. If you do, it gains haste and "When this creature dies, draw a card." Sacrifice it at the beginning of the next end step.)
// Blitz costs you pay cost {1} less for each time you've cast your commander from the command zone this game.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HENZIE_TOOLBOX_TORRE,
        "Henzie \"Toolbox\" Torre",
        "{B}{R}{G}",
        &["Devil", "Rogue"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell()
            .with_type(CardType::Creature)
            .min_mana_value(4),
        ability: Box::new(Ability::blitz_equal_to_mana_cost()),
    }))
    .with_ability(Ability::Static(StaticAbility::AlternativeCostReduction {
        cost: AlternativeCost::Blitz,
        amount: Amount::times_commander_cast(),
    }))
}
