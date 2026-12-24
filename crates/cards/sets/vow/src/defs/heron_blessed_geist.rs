use crate::helpers::*;
use crate::ids::HERON_BLESSED_GEIST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Heron-Blessed Geist: Flying
// {3}{W}, Exile this card from your graveyard: Create two 1/1 white Spirit creature tokens with flying. Activate only if you control an enchantment and only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HERON_BLESSED_GEIST, "Heron-Blessed Geist", "{4}{W}", &["Spirit"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::Activated(ActivatedAbility {
                sorcery_speed: true,
                from_graveyard: true,
                condition: Some(control_at_least(
                    ObjectFilter::permanent().with_type(CardType::Enchantment).you_control(),
                    1,
                )),
                ..ActivatedAbility::new(
                    vec![mana("{3}{W}"), Cost::ExileThis],
                    vec![],
                    Effect::create_tokens(token("vow", token_ids::SPIRIT_1_1_WHITE_FLYING), 2),
                )
            })
            .with_text("{3}{W}, Exile this card from your graveyard: Create two 1/1 white Spirit creature tokens with flying. Activate only if you control an enchantment and only as a sorcery."),
        )
}
