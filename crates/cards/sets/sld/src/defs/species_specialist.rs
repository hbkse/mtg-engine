use crate::ids::SPECIES_SPECIALIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Species Specialist: As this creature enters, choose a creature type.
// Whenever a creature of the chosen type dies, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPECIES_SPECIALIST,
        "Species Specialist",
        "{2}{B}{B}",
        &["Human", "Warrior"],
        2,
        3,
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().chosen_type()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever a creature of the chosen type dies, you may draw a card."),
    )
}
