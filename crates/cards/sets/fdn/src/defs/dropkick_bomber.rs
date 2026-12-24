use crate::helpers::*;
use crate::ids::DROPKICK_BOMBER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dropkick Bomber: Other Goblins you control get +1/+1. {R}: Until end of turn, another target Goblin you control gains flying and "When this creature deals combat damage, sacrifice it."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DROPKICK_BOMBER,
        "Dropkick Bomber",
        "{2}{R}",
        &["Goblin", "Warrior"],
        2,
        3,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Goblin")
            .you_control()
            .other(),
        1,
        1,
    ))
    .with_ability(Ability::activated(
        vec![mana("{R}")],
        vec![TargetSpec::object(
            ObjectFilter::permanent().you_control().subtype("Goblin").other(),
        )],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Flying),
            Effect::gain_ability(
                Objects::Target(0),
                *Box::new(Ability::triggered(
                    Trigger::deals_damage(ObjectFilter::attached_self(), Some(true), DamageRecipient::Anything),
                    vec![],
                    Effect::sacrifice(Objects::This),
                )),
            ),
        ]),
    ).with_text("{R}: Until end of turn, another target Goblin you control gains flying and \"When this creature deals combat damage, sacrifice it.\""))
}
