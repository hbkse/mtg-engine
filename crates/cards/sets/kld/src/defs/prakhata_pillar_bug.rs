use crate::helpers::*;
use crate::ids::PRAKHATA_PILLAR_BUG;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Prakhata Pillar-Bug: {B}: This creature gains lifelink until end of turn. (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PRAKHATA_PILLAR_BUG, "Prakhata Pillar-Bug", "{3}", &["Insect"], 2, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{B}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Lifelink),
            )
            .with_text("{B}: This creature gains lifelink until end of turn. (Damage dealt by this creature also causes you to gain that much life.)"),
        )
}
