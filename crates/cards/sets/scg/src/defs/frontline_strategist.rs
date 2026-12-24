use crate::helpers::*;
use crate::ids::FRONTLINE_STRATEGIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Frontline Strategist: Morph {W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, prevent all combat damage non-Soldier creatures would deal this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRONTLINE_STRATEGIST,
        "Frontline Strategist",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(Ability::morph("{W}"))
    .with_ability(when_turned_face_up(
        vec![],
        Effect::this_turn_only(StaticAbility::Prevent {
            combat: Some(true),
            to: None,
            to_player: None,
            from: Some(ObjectFilter::creature().not_subtype("Soldier")),
            amount: PreventionAmount::All,
            then: None,
        }),
        "When this creature is turned face up, prevent all combat damage non-Soldier creatures would deal this turn.",
    ))
}
