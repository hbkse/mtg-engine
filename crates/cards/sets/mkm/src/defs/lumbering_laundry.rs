use crate::helpers::*;
use crate::ids::LUMBERING_LAUNDRY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Lumbering Laundry: {2}: Until end of turn, you may look at face-down creatures you don't control any time.
// Disguise {5} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LUMBERING_LAUNDRY,
        "Lumbering Laundry",
        "{5}",
        &["Golem"],
        4,
        5,
    )
    .also_type(Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::MayLookAt(
                    ObjectFilter::creature().face_down(true).opponent_controls(),
                ))]),
        )
        .with_text("{2}: Until end of turn, you may look at face-down creatures you don't control any time."),
    )
    .with_ability(Ability::disguise("{5}"))
}
