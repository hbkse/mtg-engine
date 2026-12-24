use crate::helpers::*;
use crate::ids::STERLING_GROVE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Sterling Grove: Other enchantments you control have shroud. (They can't be the targets of spells or abilities.)
// {1}, Sacrifice this enchantment: Search your library for an enchantment card, reveal it, then shuffle and put that card on top.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STERLING_GROVE, "Sterling Grove", "{G}{W}")
        .with_ability(Ability::grant(
            ObjectFilter::permanent()
                .with_type(CardType::Enchantment)
                .you_control()
                .other(),
            Keyword::Shroud,
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::SacrificeThis],
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library().with_type(CardType::Enchantment),
                    1,
                    CardDestination::TopOfLibrary,
                ),
            )
            .with_text("{1}, Sacrifice this enchantment: Search your library for an enchantment card, reveal it, then shuffle and put that card on top."),
        )
}
