use crate::helpers::*;
use crate::ids::TALON_OF_PAIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Talon of Pain: Whenever a source you control other than this artifact deals damage to an opponent, put a charge counter on this artifact.
// {X}, {T}, Remove X charge counters from this artifact: It deals X damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TALON_OF_PAIN, "Talon of Pain", "{4}")
.with_ability(Ability::triggered(Trigger::deals_damage(ObjectFilter::in_zone(FilterZone::Any).you_control().other(), None, DamageRecipient::Player(Who::Opponent)), vec![], put_counters(Objects::This, named("charge"), 1)).with_text("Whenever a source you control other than this artifact deals damage to an opponent, put a charge counter on this artifact."))
.with_ability(Ability::activated(vec![
                    mana("{X}"),
                    Cost::Tap,
                    Cost::remove_counters_from(ObjectFilter::attached_self(), named("charge"), Amount::X),
                ], vec![TargetSpec::any_target()], Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            }).with_text("{X}, {T}, Remove X charge counters from this artifact: It deals X damage to any target."))
}
