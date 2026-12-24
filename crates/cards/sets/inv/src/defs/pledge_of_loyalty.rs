use crate::helpers::*;
use crate::ids::PLEDGE_OF_LOYALTY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Pledge of Loyalty: Enchant creature
// Enchanted creature has protection from each color among permanents you control. This effect doesn't remove this Aura.
pub fn card() -> CardDefinition {
    let mut card = CardDefinition::aura(
        PLEDGE_OF_LOYALTY,
        "Pledge of Loyalty",
        "{1}{W}",
        ObjectFilter::creature(),
    );
    // One grant per color: "you" is the Aura's controller, not the enchanted
    // creature's, so each is conditional on the Aura's side. Rule 702.16n:
    // only this Aura stays attached despite them.
    for color in Color::ALL {
        card = card.with_ability(Ability::as_long_as(
            you_control_one(ObjectFilter::permanent().color(color)),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached(),
                ability: Box::new(Ability::ProtectionKeepingAuras {
                    from: ObjectFilter::in_zone(FilterZone::Any).color(color),
                    keeps: ObjectFilter::attached_self(),
                }),
            },
        ));
    }
    card
}
