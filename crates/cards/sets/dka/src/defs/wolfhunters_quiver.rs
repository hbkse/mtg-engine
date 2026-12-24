use crate::ids::WOLFHUNTERS_QUIVER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wolfhunter's Quiver: Equipped creature has "{T}: This creature deals 1 damage to any target" and "{T}: This creature deals 3 damage to target Werewolf creature."
// Equip {5}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(WOLFHUNTERS_QUIVER, "Wolfhunter's Quiver", "{1}", "{5}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![Cost::Tap],
                    vec![TargetSpec::any_target()],
                    Effect::damage(1, 0),
                )
                .with_text("{T}: This creature deals 1 damage to any target"),
            ),
        }))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![Cost::Tap],
                    vec![TargetSpec::object(
                        ObjectFilter::creature().subtype("Werewolf"),
                    )],
                    Effect::damage(3, 0),
                )
                .with_text("{T}: This creature deals 3 damage to target Werewolf creature"),
            ),
        }))
}
