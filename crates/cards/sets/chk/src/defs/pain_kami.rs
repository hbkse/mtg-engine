use crate::helpers::*;
use crate::ids::PAIN_KAMI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Pain Kami: {X}{R}, Sacrifice this creature: It deals X damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PAIN_KAMI, "Pain Kami", "{2}{R}", &["Spirit"], 2, 2).with_ability(
        Ability::activated(
            vec![mana("{X}{R}"), Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
        )
        .with_text("{X}{R}, Sacrifice this creature: It deals X damage to target creature."),
    )
}
