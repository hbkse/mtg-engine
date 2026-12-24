use crate::ids::PENTARCH_WARD;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Pentarch Ward: Enchant creature
// As this Aura enters, choose a color.
// When this Aura enters, draw a card.
// Enchanted creature has protection from the chosen color. This effect doesn't remove this Aura.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PENTARCH_WARD,
        "Pentarch Ward",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this Aura enters, draw a card."),
    )
    // Rule 702.16n: only this Aura stays attached despite it.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::ProtectionKeepingAuras {
            from: ObjectFilter::in_zone(FilterZone::Any).chosen_color(),
            keeps: ObjectFilter::attached_self(),
        }),
    }))
}
