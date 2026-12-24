use crate::ids::BURNISHED_HART;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Burnished Hart: {3}, Sacrifice this creature: Search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BURNISHED_HART, "Burnished Hart", "{3}", &["Elk"], 2, 2)
        .also_type(Artifact)
        .with_ability(Ability::activated(
            vec![
                Cost::Mana(ManaCost::parse("{3}").unwrap()),
                Cost::SacrificeThis,
            ],
            vec![],
            Effect::search_library(ObjectFilter::basic_land_card_in_library(), 2, CardDestination::BattlefieldTapped),
        ).with_text("{3}, Sacrifice this creature: Search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle."))
}
