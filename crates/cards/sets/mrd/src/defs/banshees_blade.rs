use crate::helpers::*;
use crate::ids::BANSHEES_BLADE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::ObjectFilter;

// Banshee's Blade: Equipped creature gets +1/+1 for each charge counter on this Equipment.
// Whenever equipped creature deals combat damage, put a charge counter on this Equipment.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    let charge = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("charge")),
    };
    CardDefinition::artifact(BANSHEES_BLADE, "Banshee's Blade", "{2}")
.with_subtypes(&["Equipment"])
.with_ability(Ability::equip("{2}"))
.with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: charge(),
            toughness: charge(),
        }))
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
            .with_text("Whenever equipped creature deals combat damage, put a charge counter on this Equipment."),
        )
}
