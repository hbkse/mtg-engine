use crate::ids::BLISTERING_FIRECAT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::*;

// Blistering Firecat: Trample, haste
// At the beginning of the end step, sacrifice this creature.
// Morph {R}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLISTERING_FIRECAT,
        "Blistering Firecat",
        "{1}{R}{R}{R}",
        &["Elemental", "Cat"],
        7,
        1,
    )
    .with_keywords(&[Keyword::Trample, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("At the beginning of the end step, sacrifice this creature."),
    )
    .with_ability(Ability::morph("{R}{R}"))
}
