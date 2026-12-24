use crate::helpers::*;
use crate::ids::GENJU_OF_THE_SPIRES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Genju of the Spires: Enchant Mountain
// {2}: Enchanted Mountain becomes a 6/1 red Spirit creature until end of turn. It's still a land.
// When enchanted Mountain is put into a graveyard, you may return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(GENJU_OF_THE_SPIRES, "Genju of the Spires", "{R}", ObjectFilter::permanent().subtype("Mountain"))
.with_ability(genju_animates(CharacteristicChanges { set_base_pt: Some((6, 1)), set_colors: Some(vec![Color::Red]), ..Default::default() }, "{2}: Enchanted Mountain becomes a 6/1 red Spirit creature until end of turn. It's still a land."))
.with_ability(genju_returns("When enchanted Mountain is put into a graveyard, you may return this card from your graveyard to your hand."))
}
