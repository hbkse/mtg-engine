use crate::helpers::*;
use crate::ids::GENJU_OF_THE_FIELDS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Genju of the Fields: Enchant Plains
// {2}: Until end of turn, enchanted Plains becomes a 2/5 white Spirit creature with "Whenever this creature deals damage, its controller gains that much life." It's still a land.
// When enchanted Plains is put into a graveyard, you may return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(GENJU_OF_THE_FIELDS, "Genju of the Fields", "{W}", ObjectFilter::permanent().subtype("Plains"))
.with_ability(genju_animates(CharacteristicChanges {
    set_base_pt: Some((2, 5)), set_colors: Some(vec![Color::White]),
    add_abilities: vec![Ability::triggered(Trigger::deals_damage(ObjectFilter::attached_self(), None, DamageRecipient::Anything), vec![],
        Effect::GainLife { player: PlayerRef::Controller, amount: Amount::EventAmount })
        .with_text("Whenever this creature deals damage, its controller gains that much life.")],
    ..Default::default()
}, "{2}: Until end of turn, enchanted Plains becomes a 2/5 white Spirit creature with \"Whenever this creature deals damage, its controller gains that much life.\" It's still a land."))
.with_ability(genju_returns("When enchanted Plains is put into a graveyard, you may return this card from your graveyard to your hand."))
}
