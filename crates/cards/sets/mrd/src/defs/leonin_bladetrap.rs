use crate::helpers::*;
use crate::ids::LEONIN_BLADETRAP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Leonin Bladetrap: Flash (You may cast this spell any time you could cast an instant.)
// {2}, Sacrifice this artifact: It deals 2 damage to each attacking creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LEONIN_BLADETRAP, "Leonin Bladetrap", "{3}")
.with_keywords(&[Keyword::Flash])
.with_ability(Ability::activated(vec![mana("{2}"), Cost::SacrificeThis], vec![], Effect::damage(2, DamageTo::Each(ObjectFilter::creature().attacking().without_keyword(Keyword::Flying)))).with_text("{2}, Sacrifice this artifact: It deals 2 damage to each attacking creature without flying."))
}
