use crate::ids::LAVA_DART;
use mtg_engine_core::ability::{Ability, Cost, KeywordCost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lava Dart: Lava Dart deals 1 damage to any target.
// Flashback—Sacrifice a Mountain. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(LAVA_DART, "Lava Dart", "{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(1, 0))
        .with_ability(Ability::Flashback(KeywordCost::Mana(ManaCost::default())))
        .with_ability(Ability::FlashbackAdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent().subtype("Mountain").you_control(),
        )))
}
