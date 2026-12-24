use crate::ids::REMOVE_ENCHANTMENTS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Remove Enchantments: Return to your hand all enchantments you both own and control, all Auras you own attached to permanents you control, and all Auras you own attached to attacking creatures your opponents control. Then destroy all other enchantments you control, all other Auras attached to permanents you control, and all other Auras attached to attacking creatures your opponents control.
pub fn card() -> CardDefinition {
    let yours = || {
        ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
            ObjectFilter::permanent()
                .subtype("Aura")
                .attached_to(ObjectFilter::permanent().you_control()),
            ObjectFilter::permanent()
                .subtype("Aura")
                .attached_to(ObjectFilter::creature().attacking().opponent_controls()),
        ])
    };
    CardDefinition::instant(REMOVE_ENCHANTMENTS, "Remove Enchantments", "{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Matching(
                ObjectFilter::permanent().you_own().any_of(vec![
                    ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .you_control(),
                    yours(),
                ]),
            )),
            Effect::Destroy(Objects::Matching(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .you_control(),
                    yours(),
                ]))),
        ]),
    )
}
