use crate::helpers::*;
use crate::ids::UMEZAWAS_JITTE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::ActivatedAbility;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::SpellMode;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Umezawa's Jitte: Whenever equipped creature deals combat damage, put two charge counters on Umezawa's Jitte.
// Remove a charge counter from Umezawa's Jitte: Choose one —
// • Equipped creature gets +2/+2 until end of turn.
// • Target creature gets -1/-1 until end of turn.
// • You gain 2 life.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(UMEZAWAS_JITTE, "Umezawa's Jitte", "{2}")
.with_subtypes(&["Equipment"])
.legendary()
.with_ability(Ability::equip("{2}"))
.with_ability(Ability::triggered(Trigger::deals_damage(ObjectFilter::attached(), Some(true), DamageRecipient::Anything), vec![], put_counters(Objects::This, named("charge"), 2)).with_text("Whenever equipped creature deals combat damage, put two charge counters on Umezawa's Jitte."))
// Rules 700.2 / 700.2a: the mode is chosen as it's activated.
.with_ability(Ability::Activated(ActivatedAbility {
    modes: vec![
        SpellMode::new(vec![], Effect::Pump { what: Objects::Attached, power: Amount::Fixed(2), toughness: Amount::Fixed(2) }),
        SpellMode::new(vec![TargetSpec::creature()], Effect::pump(0, -1, -1)),
        SpellMode::new(vec![], Effect::gain_life(2)),
    ],
    ..ActivatedAbility::new(vec![Cost::RemoveCounters { counter: named("charge"), count: 1 }], vec![], Effect::seq(vec![]))
}).with_text("Remove a charge counter from Umezawa's Jitte: Choose one —"))
}
