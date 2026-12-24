use crate::helpers::*;
use crate::ids::CEREMONIAL_KNIFE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Ceremonial Knife: Equipped creature gets +1/+0 and has "Whenever this creature deals combat damage, create a Blood token." (It's an artifact with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(CEREMONIAL_KNIFE, "Ceremonial Knife", "{1}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::deals_damage(
                        ObjectFilter::attached_self(),
                        Some(true),
                        DamageRecipient::Anything,
                    ),
                    vec![],
                    Effect::create_tokens_for(
                        mtg_engine_core::effect::PlayerRef::Controller,
                        token("vow", token_ids::BLOOD),
                        Amount::Fixed(1),
                    ),
                )
                .with_text("Whenever this creature deals combat damage, create a Blood token."),
            ),
        }))
}
