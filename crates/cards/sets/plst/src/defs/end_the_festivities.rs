use crate::ids::END_THE_FESTIVITIES;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// End the Festivities: End the Festivities deals 1 damage to each opponent and each creature and planeswalker they control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(END_THE_FESTIVITIES, "End the Festivities", "{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Several(vec![
                DamageTo::Players(PlayerRef::EachOpponent),
                DamageTo::Each(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Creature, CardType::Planeswalker])
                        .opponent_controls(),
                ),
            ]),
            amount: Amount::Fixed(1),
        },
    )
}
