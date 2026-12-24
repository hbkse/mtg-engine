use crate::helpers::*;
use crate::ids::BLASPHEMOUS_ACT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Blasphemous Act: This spell costs {1} less to cast for each creature on the battlefield.
// Blasphemous Act deals 13 damage to each creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLASPHEMOUS_ACT, "Blasphemous Act", "{8}{R}")
        .with_ability(Ability::CostsLessBy(count(ObjectFilter::creature())))
        .spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::Fixed(13),
            },
        )
}
