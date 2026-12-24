use crate::ids::SORCERERS_WAND;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sorcerer's Wand: Equipped creature has "{T}: This creature deals 1 damage to target player or planeswalker. If this creature is a Wizard, it deals 2 damage instead."
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SORCERERS_WAND, "Sorcerer's Wand", "{1}", "{3}").with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![Cost::Tap],
                    vec![TargetSpec::player_or_planeswalker()],
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        // Judged as it resolves; the creature is the source.
                        amount: Amount::IfElse {
                            condition: Box::new(Condition::Matches {
                                what: Objects::This,
                                filter: ObjectFilter::creature().subtype("Wizard"),
                            }),
                            then: Box::new(Amount::Fixed(2)),
                            otherwise: Box::new(Amount::Fixed(1)),
                        },
                    },
                )
                .with_text("{T}: This creature deals 1 damage to target player or planeswalker. If this creature is a Wizard, it deals 2 damage instead."),
            ),
        }),
    )
}
