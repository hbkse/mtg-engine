use crate::helpers::*;
use crate::ids::EARTHSHAKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Earthshaker: Whenever you cast a Spirit or Arcane spell, this creature deals 2 damage to each creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EARTHSHAKER, "Earthshaker", "{4}{R}{R}", &["Spirit"], 4, 5)
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![], Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature().without_keyword(Flying)),
            amount: Amount::Fixed(2),
        }).with_text("Whenever you cast a Spirit or Arcane spell, this creature deals 2 damage to each creature without flying."))
}
