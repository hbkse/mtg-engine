use crate::ids::NEGLECTED_HEIRLOOM_ASHMOUTH_BLADE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Neglected Heirloom: Equipped creature gets +1/+1.
// When equipped creature transforms, transform this Equipment.
// Equip {1}
// // Ashmouth Blade: Equipped creature gets +3/+3 and has first strike.
// Equip {3}
pub fn card() -> CardDefinition {
    let ashmouth = CardDefinition::equipment(
        NEGLECTED_HEIRLOOM_ASHMOUTH_BLADE,
        "Ashmouth Blade",
        "",
        "{3}",
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(Ability::grant(
        ObjectFilter::attached(),
        Keyword::FirstStrike,
    ));
    CardDefinition::equipment(
        NEGLECTED_HEIRLOOM_ASHMOUTH_BLADE,
        "Neglected Heirloom",
        "{1}",
        "{1}",
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::Transformed).object(ObjectFilter::attached())),
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("When equipped creature transforms, transform this Equipment."),
    )
    .with_back_face(ashmouth)
}
