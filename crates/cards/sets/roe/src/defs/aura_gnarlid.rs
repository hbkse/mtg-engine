use crate::helpers::*;
use crate::ids::AURA_GNARLID;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Aura Gnarlid: Creatures with power less than this creature's power can't block it.
// This creature gets +1/+1 for each Aura on the battlefield.
pub fn card() -> CardDefinition {
    let auras = || count(ObjectFilter::permanent().subtype("Aura"));
    CardDefinition::creature(AURA_GNARLID, "Aura Gnarlid", "{2}{G}", &["Beast"], 2, 2)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power_amount(
                Amount::Minus(
                    Box::new(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    }),
                    Box::new(Amount::Fixed(1)),
                ),
            )),
        }))
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: auras(),
            toughness: auras(),
        }))
}
