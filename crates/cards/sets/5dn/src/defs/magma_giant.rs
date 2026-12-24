use crate::ids::MAGMA_GIANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Magma Giant: When this creature enters, it deals 2 damage to each creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAGMA_GIANT, "Magma Giant", "{5}{R}{R}", &["Giant"], 5, 5)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Several(vec![
                        DamageTo::Each(ObjectFilter::creature()),
                        DamageTo::Players(PlayerRef::EachPlayer),
                    ]),
                    amount: Amount::Fixed(2),
                },
            )
            .with_text(
                "When this creature enters, it deals 2 damage to each creature and each player.",
            ),
        )
}
