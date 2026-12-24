use crate::helpers::*;
use crate::ids::GENJU_OF_THE_CEDARS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Genju of the Cedars: Enchant Forest
// {2}: Enchanted Forest becomes a 4/4 green Spirit creature until end of turn. It's still a land.
// When enchanted Forest is put into a graveyard, you may return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(GENJU_OF_THE_CEDARS, "Genju of the Cedars", "{G}", ObjectFilter::permanent().subtype("Forest"))
.with_ability(genju_animates(CharacteristicChanges { set_base_pt: Some((4, 4)), set_colors: Some(vec![Color::Green]), ..Default::default() }, "{2}: Enchanted Forest becomes a 4/4 green Spirit creature until end of turn. It's still a land."))
.with_ability(genju_returns("When enchanted Forest is put into a graveyard, you may return this card from your graveyard to your hand."))
}
