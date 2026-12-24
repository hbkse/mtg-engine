use crate::helpers::*;
use crate::ids::KOMA_WORLD_EATER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Koma, World-Eater: This spell can't be countered. Trample, ward {4}. Whenever Koma deals combat damage to a player, create four 3/3 blue Serpent creature tokens named Koma's Coil.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOMA_WORLD_EATER,
        "Koma, World-Eater",
        "{3}{G}{G}{U}{U}",
        &["Serpent"],
        8,
        12,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_keywords(&[Trample])
    .with_ability(Ability::ward("{4}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::create_tokens(token("fdn", token_ids::KOMAS_COIL), 4),
        )
        .with_text("Whenever Koma deals combat damage to a player, create four 3/3 blue Serpent creature tokens named Koma's Coil."),
    )
}
