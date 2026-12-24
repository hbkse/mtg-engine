use crate::helpers::*;
use crate::ids::WICKED_VISITOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Wicked Visitor: Whenever an enchantment you control is put into a graveyard from the battlefield, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WICKED_VISITOR, "Wicked Visitor", "{1}{B}", &["Nightmare"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .you_control(),
                    FilterZone::Battlefield,
                ),
                vec![],
                lose(1, PlayerRef::EachOpponent),
            )
            .with_text("Whenever an enchantment you control is put into a graveyard from the battlefield, each opponent loses 1 life."),
        )
}
