use crate::helpers::*;
use crate::ids::GREENBELT_RADICAL;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Greenbelt Radical: Disguise {5}{G}{G} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
// When this creature is turned face up, put a +1/+1 counter on each creature you control. Creatures you control gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREENBELT_RADICAL,
        "Greenbelt Radical",
        "{3}{G}",
        &["Centaur", "Citizen"],
        4,
        4,
    )
    .with_ability(Ability::disguise("{5}{G}{G}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![],
            Effect::seq(vec![
                plus_one(Objects::Matching(creatures_you_control()), 1),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Trample),
            ]),
        )
        .with_text("When this creature is turned face up, put a +1/+1 counter on each creature you control. Creatures you control gain trample until end of turn."),
    )
}
