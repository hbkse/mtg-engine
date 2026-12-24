use crate::helpers::*;
use crate::ids::FLICKERING_WARD;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Flickering Ward: Enchant creature
// As this Aura enters, choose a color.
// Enchanted creature has protection from the chosen color. This effect doesn't remove this Aura.
// {W}: Return this Aura to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FLICKERING_WARD,
        "Flickering Ward",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
    // Rule 702.16n: only this Aura stays attached despite it.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::ProtectionKeepingAuras {
            from: ObjectFilter::in_zone(FilterZone::Any).chosen_color(),
            keeps: ObjectFilter::attached_self(),
        }),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{W}: Return this Aura to its owner's hand."),
    )
}
