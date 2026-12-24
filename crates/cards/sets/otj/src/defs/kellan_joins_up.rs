use crate::helpers::*;
use crate::ids::KELLAN_JOINS_UP;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Kellan Joins Up: When Kellan Joins Up enters, you may exile a nonland card with mana value 3 or less from your hand. If you do, it becomes plotted. (You may cast it as a sorcery on a later turn without paying its mana cost.)
// Whenever a legendary creature you control enters, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(KELLAN_JOINS_UP, "Kellan Joins Up", "{G}{W}{U}")
        .legendary()
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![], may_exile_from_hand_plotted(3))
                .with_text("When Kellan Joins Up enters, you may exile a nonland card with mana value 3 or less from your hand. If you do, it becomes plotted."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::creature()
                        .you_control()
                        .supertype(Supertype::Legendary),
                ),
                vec![],
                plus_one_counter(Objects::Matching(creatures_you_control())),
            )
            .with_text("Whenever a legendary creature you control enters, put a +1/+1 counter on each creature you control."),
        )
}
