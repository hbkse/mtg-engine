use crate::helpers::*;
use crate::ids::DRAGON_TEMPEST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dragon Tempest: Whenever a creature you control with flying enters, it gains haste until end of turn.
// Whenever a Dragon you control enters, it deals X damage to any target, where X is the number of Dragons you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DRAGON_TEMPEST, "Dragon Tempest", "{1}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control().with_keyword(Keyword::Flying)),
                vec![],
                Effect::gain_keyword(Objects::Triggering, Keyword::Haste),
            )
            .with_text("Whenever a creature you control with flying enters, it gains haste until end of turn."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().you_control().subtype("Dragon")),
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::Triggering,
                    to: DamageTo::Target(0),
                    amount: count(ObjectFilter::permanent().you_control().subtype("Dragon")),
                },
            )
            .with_text("Whenever a Dragon you control enters, it deals X damage to any target, where X is the number of Dragons you control."),
        )
}
