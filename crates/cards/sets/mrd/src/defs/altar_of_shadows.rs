use crate::helpers::*;
use crate::ids::ALTAR_OF_SHADOWS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Altar of Shadows: At the beginning of your first main phase, add {B} for each charge counter on this artifact.
// {7}, {T}: Destroy target creature. Then put a charge counter on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ALTAR_OF_SHADOWS, "Altar of Shadows", "{7}")
.with_ability(
            // Rule 505.1a: the first main phase is the precombat one.
            Ability::triggered(
                Trigger::step_begins(Step::PrecombatMain, Who::You),
                vec![],
                Effect::produce(ManaProduce::ChoiceCounted {
                    options: vec![ManaType::Black],
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("charge")),
                    },
                }),
            )
            .with_text("At the beginning of your first main phase, add {B} for each charge counter on this artifact."),
        )
.with_ability(Ability::activated(vec![mana("{7}"), Cost::Tap], vec![TargetSpec::creature()], Effect::seq(vec![Effect::Destroy(Objects::Target(0)), put_counters(Objects::This, named("charge"), 1)])).with_text("{7}, {T}: Destroy target creature. Then put a charge counter on this artifact."))
}
