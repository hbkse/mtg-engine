use crate::ids::VOLATILE_RIG;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Volatile Rig: Trample
// This creature attacks each combat if able.
// Whenever this creature is dealt damage, flip a coin. If you lose the flip, sacrifice this creature.
// When this creature dies, flip a coin. If you lose the flip, it deals 4 damage to each creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VOLATILE_RIG, "Volatile Rig", "{4}", &["Construct"], 4, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AttacksEachCombatIfAble,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::dealt_damage(ObjectFilter::attached_self()),
                vec![],
                Effect::flip_coin(
                    None,
                    Some(Effect::Sacrifice {
                        what: Objects::This,
                        player: None,
                    }),
                ),
            )
            .with_text("Whenever this creature is dealt damage, flip a coin. If you lose the flip, sacrifice this creature."),
        )
        .with_ability(
            Ability::when_dies(Effect::flip_coin(
                None,
                Some(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Several(vec![
                        DamageTo::Each(ObjectFilter::creature()),
                        DamageTo::Players(PlayerRef::EachPlayer),
                    ]),
                    amount: Amount::Fixed(4),
                }),
            ))
            .with_text("When this creature dies, flip a coin. If you lose the flip, it deals 4 damage to each creature and each player."),
        )
}
