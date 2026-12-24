use crate::helpers::*;
use crate::ids::REFRACTION_TRAP;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Condition, DamageShield, DamageTo, Effect, Objects, PlayerRef,
};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Refraction Trap: If an opponent cast a red instant or sorcery spell this turn, you may pay {W} rather than pay this spell's mana cost.
// Prevent the next 3 damage that a source of your choice would deal to you and/or permanents you control this turn. If damage is prevented this way, Refraction Trap deals that much damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REFRACTION_TRAP, "Refraction Trap", "{3}{W}")
        .with_subtypes(&["Trap"])
        .with_ability(Ability::AlternativeCost {
            cost: cost("{W}"),
            condition: Some(Condition::happened_this_turn(EventFilter::cast(
                Who::Opponent,
                ObjectFilter::spell()
                    .color(Color::Red)
                    .any_type(&[CardType::Instant, CardType::Sorcery]),
            ))),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::any_target()],
            // One shield of 3 for you and your permanents together (rule 615.7).
            DamageShield::to(DamageTo::Several(vec![
                DamageTo::Players(PlayerRef::Controller),
                DamageTo::Each(ObjectFilter::permanent().you_control()),
            ]))
            .next(Amount::Fixed(3))
            .then(Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::EventAmount,
            })
            .from_chosen_source(ObjectFilter::in_zone(FilterZone::Any)),
        )
}
