use crate::helpers::*;
use crate::ids::BOON_OF_THE_SPIRIT_REALM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Boon of the Spirit Realm: Constellation — Whenever this enchantment or another enchantment you control enters, put a blessing counter on this enchantment.
// Creatures you control get +1/+1 for each blessing counter on this enchantment.
pub fn card() -> CardDefinition {
    let blessings = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("blessing")),
    };
    CardDefinition::enchantment(BOON_OF_THE_SPIRIT_REALM, "Boon of the Spirit Realm", "{3}{W}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .you_control()
                        .other(),
                ])),
                vec![],
                put_counters(Objects::This, named("blessing"), 1),
            )
            .with_text("Constellation — Whenever this enchantment or another enchantment you control enters, put a blessing counter on this enchantment."),
        )
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control(),
            power: blessings(),
            toughness: blessings(),
        }))
}
