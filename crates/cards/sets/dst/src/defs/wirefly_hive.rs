use crate::helpers::*;
use crate::ids::WIREFLY_HIVE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Wirefly Hive: {3}, {T}: Flip a coin. If you win the flip, create a 2/2 colorless Insect artifact creature token with flying named Wirefly. If you lose the flip, destroy all permanents named Wirefly.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WIREFLY_HIVE, "Wirefly Hive", "{3}")
.with_ability(Ability::activated(vec![mana("{3}"), Cost::Tap], vec![], Effect::flip_coin(Some(Effect::create_tokens(CardDefinition::creature_token("Wirefly", &[], &["Insect"], 2, 2).also_type(CardType::Artifact).with_keywords(&[Keyword::Flying]), 1)), Some(Effect::Destroy(Objects::Matching(ObjectFilter::permanent().named("Wirefly")))))).with_text("{3}, {T}: Flip a coin. If you win the flip, create a 2/2 colorless Insect artifact creature token with flying named Wirefly. If you lose the flip, destroy all permanents named Wirefly."))
}
