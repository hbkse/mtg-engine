use crate::helpers::instant_or_sorcery_spell;
use crate::ids::SENTINEL_TOWER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::TargetSpec;

// Sentinel Tower: Whenever an instant or sorcery spell is cast during your turn, this artifact deals damage to any target equal to 1 plus the number of instant and sorcery spells cast before that spell this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SENTINEL_TOWER, "Sentinel Tower", "{4}").with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::casts(Who::Any, instant_or_sorcery_spell())),
                condition: Condition::YourTurn,
            },
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Plus(
                    Box::new(Amount::spells_cast_this_turn_before(
                        EventFilter::cast(Who::Any, instant_or_sorcery_spell()),
                        Objects::Triggering,
                    )),
                    1,
                ),
            },
        )
        .with_text("Whenever an instant or sorcery spell is cast during your turn, this artifact deals damage to any target equal to 1 plus the number of instant and sorcery spells cast before that spell this turn."),
    )
}
