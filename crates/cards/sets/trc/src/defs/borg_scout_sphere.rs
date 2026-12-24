use crate::helpers::*;
use crate::ids::BORG_SCOUT_SPHERE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::Predicate;

// Borg Scout Sphere: When this Spacecraft enters, draw a card.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 6+.)
// 6+ | Artifact creatures you control have flying.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BORG_SCOUT_SPHERE, "Borg Scout Sphere", "{2}{U}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(5, 5)
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this Spacecraft enters, draw a card."),
        )
        .with_ability(Ability::station())
        .station_symbol(
            6,
            vec![Ability::grant(
                creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
                Keyword::Flying,
            )],
            true,
        )
}
