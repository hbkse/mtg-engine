use crate::helpers::*;
use crate::ids::SKIRK_VOLCANIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Skirk Volcanist: Morph—Sacrifice two Mountains. (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, it deals 3 damage divided as you choose among one, two, or three target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKIRK_VOLCANIST,
        "Skirk Volcanist",
        "{3}{R}",
        &["Goblin"],
        3,
        1,
    )
    .with_ability(Ability::morph_with(vec![Cost::sacrifice_permanents(
        of_type("Mountain"),
        2,
        vec![],
    )]))
    .with_ability(when_turned_face_up(
        vec![TargetSpec::creature().divided_among_at_most(3, 3)],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
        "When this creature is turned face up, it deals 3 damage divided as you choose among one, two, or three target creatures.",
    ))
}
