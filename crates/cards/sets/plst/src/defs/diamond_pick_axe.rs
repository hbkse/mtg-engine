use crate::helpers::*;
use crate::ids::DIAMOND_PICK_AXE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Diamond Pick-Axe: Indestructible (Effects that say "destroy" don't destroy this Equipment.)
// Equipped creature gets +1/+1 and has "Whenever this creature attacks, create a Treasure token." (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(DIAMOND_PICK_AXE, "Diamond Pick-Axe", "{R}", "{2}")
        .with_keywords(&[Keyword::Indestructible])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::when_attacks(Effect::create_tokens(token("lci", token_ids::TREASURE), 1))
                    .with_text("Whenever this creature attacks, create a Treasure token."),
            ),
        }))
}
