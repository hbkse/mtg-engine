use crate::ids::CASTING_OF_BONES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Casting of Bones: Enchant creature
// When enchanted creature dies, draw three cards, then discard one of them.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CASTING_OF_BONES,
        "Casting of Bones",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::seq(vec![
                Effect::draw(3).named("drawn"),
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::card_in_hand().among(Objects::named("drawn")),
                    1,
                )
                .named("chosen"),
                Effect::DiscardObjects(Objects::named("chosen")),
            ]),
        )
        .with_text("When enchanted creature dies, draw three cards, then discard one of them."),
    )
}
