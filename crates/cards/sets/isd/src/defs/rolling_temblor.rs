use crate::ids::ROLLING_TEMBLOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rolling Temblor: Rolling Temblor deals 2 damage to each creature without flying.
// Flashback {4}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROLLING_TEMBLOR, "Rolling Temblor", "{2}{R}")
        .with_ability(Ability::flashback("{4}{R}{R}"))
        .spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)),
                amount: Amount::Fixed(2),
            },
        )
}
