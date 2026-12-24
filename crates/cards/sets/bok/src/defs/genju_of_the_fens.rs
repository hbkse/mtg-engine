use crate::helpers::*;
use crate::ids::GENJU_OF_THE_FENS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Genju of the Fens: Enchant Swamp
// {2}: Until end of turn, enchanted Swamp becomes a 2/2 black Spirit creature with "{B}: This creature gets +1/+1 until end of turn." It's still a land.
// When enchanted Swamp is put into a graveyard, you may return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(GENJU_OF_THE_FENS, "Genju of the Fens", "{B}", ObjectFilter::permanent().subtype("Swamp"))
.with_ability(genju_animates(CharacteristicChanges { set_base_pt: Some((2, 2)), set_colors: Some(vec![Color::Black]), add_abilities: vec![Ability::activated(vec![mana("{B}")], vec![], Effect::pump_self(1, 1)).with_text("{B}: This creature gets +1/+1 until end of turn.")], ..Default::default() }, "{2}: Until end of turn, enchanted Swamp becomes a 2/2 black Spirit creature with \"{B}: This creature gets +1/+1 until end of turn.\" It's still a land."))
.with_ability(genju_returns("When enchanted Swamp is put into a graveyard, you may return this card from your graveyard to your hand."))
}
