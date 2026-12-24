use crate::helpers::*;
use crate::ids::MYR_RESERVOIR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::*;

// Myr Reservoir: {T}: Add {C}{C}. Spend this mana only to cast Myr spells or activate abilities of Myr.
// {3}, {T}: Return target Myr card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MYR_RESERVOIR, "Myr Reservoir", "{3}")
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![ManaType::Colorless, ManaType::Colorless]),
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().subtype("Myr")),
                abilities_of: Some(ObjectFilter::permanent().subtype("Myr")),
                other_costs: false,
                equip_abilities: false,
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().you_own().subtype("Myr"),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("{3}, {T}: Return target Myr card from your graveyard to your hand."),
        )
}
