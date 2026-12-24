use crate::ids::PAINTERS_SERVANT;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Painter's Servant: As this creature enters, choose a color.
// All cards that aren't on the battlefield, spells, and permanents are the chosen color in addition to their other colors.
pub fn card() -> CardDefinition {
    // Rules 105.3 / 613.1e: one static per zone the objects can be in
    // (cards outside the battlefield, spells, permanents), as static
    // abilities reach other zones only when their filter names the zone
    // (611.3a).
    let chosen_color = |zone: FilterZone| {
        Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::in_zone(zone),
            changes: CharacteristicChanges {
                add_chosen_color: true,
                ..Default::default()
            },
        })
    };
    let mut card = CardDefinition::creature(
        PAINTERS_SERVANT,
        "Painter's Servant",
        "{2}",
        &["Scarecrow"],
        1,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color));
    for zone in [
        FilterZone::Battlefield,
        FilterZone::Stack,
        FilterZone::Hand,
        FilterZone::Library,
        FilterZone::Graveyard,
        FilterZone::Exile,
    ] {
        card = card.with_ability(chosen_color(zone));
    }
    card
}
