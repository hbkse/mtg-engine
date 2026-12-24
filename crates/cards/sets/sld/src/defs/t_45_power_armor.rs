use crate::helpers::*;
use crate::ids::T_45_POWER_ARMOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;

// T-45 Power Armor: When this Equipment enters, you get {E}{E} (two energy counters).
// Equipped creature gets +3/+3 and doesn't untap during its controller's untap step.
// At the beginning of your upkeep, you may pay {E}. If you do, untap equipped creature, then put your choice of a menace, trample, or lifelink counter on it.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(T_45_POWER_ARMOR, "T-45 Power Armor", "{2}", "{3}")
.with_ability(Ability::when_enters(Effect::energy(PlayerRef::Controller, 2)).with_text("When this Equipment enters, you get {E}{E} (two energy counters)."))
.with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
.with_ability(Ability::Static(StaticAbility::Restriction {
    filter: ObjectFilter::attached(),
    restriction: Restriction::DoesntUntap,
}))
.with_ability(
    Ability::triggered(
        Trigger::your_upkeep(),
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Energy { amount: Amount::Fixed(1) },
            then: Some(Box::new(Effect::seq(vec![
                Effect::Untap(Objects::Attached),
                Effect::ChoiceOf(
                    ["menace", "trample", "lifelink"]
                        .map(|counter| put_counters(Objects::Attached, named(counter), 1))
                        .to_vec(),
                ),
            ]))),
            otherwise: None,
        },
    )
    .with_text("At the beginning of your upkeep, you may pay {E}. If you do, untap equipped creature, then put your choice of a menace, trample, or lifelink counter on it."),
)
}
