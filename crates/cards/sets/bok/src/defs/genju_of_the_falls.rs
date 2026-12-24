use crate::helpers::*;
use crate::ids::GENJU_OF_THE_FALLS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Genju of the Falls: Enchant Island
// {2}: Enchanted Island becomes a 3/2 blue Spirit creature with flying until end of turn. It's still a land.
// When enchanted Island is put into a graveyard, you may return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(GENJU_OF_THE_FALLS, "Genju of the Falls", "{U}", ObjectFilter::permanent().subtype("Island"))
.with_ability(genju_animates(CharacteristicChanges { set_base_pt: Some((3, 2)), set_colors: Some(vec![Color::Blue]), add_abilities: vec![Ability::Keyword(Keyword::Flying)], ..Default::default() }, "{2}: Enchanted Island becomes a 3/2 blue Spirit creature with flying until end of turn. It's still a land."))
.with_ability(genju_returns("When enchanted Island is put into a graveyard, you may return this card from your graveyard to your hand."))
}
