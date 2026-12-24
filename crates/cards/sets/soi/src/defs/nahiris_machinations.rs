use crate::helpers::*;
use crate::ids::NAHIRIS_MACHINATIONS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Nahiri's Machinations: At the beginning of combat on your turn, target creature you control gains indestructible until end of turn.
// {1}{R}: This enchantment deals 1 damage to target blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NAHIRIS_MACHINATIONS, "Nahiri's Machinations", "{1}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::creature().you_control()],
                Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
            )
            .with_text("At the beginning of combat on your turn, target creature you control gains indestructible until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}")],
                vec![TargetSpec::object(
                    ObjectFilter::creature().is_blocking(),
                )],
                Effect::damage(1, 0),
            )
            .with_text("{1}{R}: This enchantment deals 1 damage to target blocking creature."),
        )
}
