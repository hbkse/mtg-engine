use crate::helpers::*;
use crate::ids::LOST_JITTE;
use mtg_engine_core::ability::{
    Ability, ActivatedAbility, Cost, DamageRecipient, Restriction, SpellMode, Trigger,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lost Jitte: Whenever equipped creature deals combat damage, put a charge counter on Lost Jitte.
// Remove a charge counter from Lost Jitte: Choose one —
// • Untap target land.
// • Target creature can't block this turn.
// • Put a +1/+1 counter on equipped creature.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(LOST_JITTE, "Lost Jitte", "{1}", "{1}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached(),
                    Some(true),
                    DamageRecipient::Anything,
                ),
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("Whenever equipped creature deals combat damage, put a charge counter on Lost Jitte."),
        )
        .with_ability(
            // Rules 700.2 / 700.2a: the mode is chosen as it's activated.
            Ability::Activated(ActivatedAbility {
                modes: vec![
                    SpellMode::new(
                        vec![TargetSpec::object(
                            ObjectFilter::permanent().with_type(CardType::Land),
                        )],
                        Effect::Untap(Objects::Target(0)),
                    ),
                    SpellMode::new(
                        vec![TargetSpec::creature()],
                        Effect::restrict(Objects::Target(0), Restriction::CantBlock),
                    ),
                    SpellMode::new(vec![], plus_one(Objects::Attached, 1)),
                ],
                ..ActivatedAbility::new(
                    vec![Cost::RemoveCounters {
                        counter: named("charge"),
                        count: 1,
                    }],
                    vec![],
                    Effect::seq(vec![]),
                )
            })
            .with_text("Remove a charge counter from Lost Jitte: Choose one —"),
        )
}
