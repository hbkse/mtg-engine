use crate::helpers::*;
use crate::ids::EYES_EVERYWHERE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Eyes Everywhere: At the beginning of your upkeep, scry 1.
// {5}{U}: Exchange control of this enchantment and target nonland permanent. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(EYES_EVERYWHERE, "Eyes Everywhere", "{2}{U}")
        .with_ability(
            Ability::triggered(Trigger::your_upkeep(), vec![], Effect::scry(1))
                .with_text("At the beginning of your upkeep, scry 1."),
        )
        .with_ability(
            Ability::Activated(ActivatedAbility {
                sorcery_speed: true,
                ..ActivatedAbility::new(
                    vec![mana("{5}{U}")],
                    vec![TargetSpec::object(nonland_permanent())],
                    Effect::ExchangeControl {
                        a: Objects::This,
                        b: Objects::Target(0),
                    },
                )
            })
            .with_text("{5}{U}: Exchange control of this enchantment and target nonland permanent. Activate only as a sorcery."),
        )
}
