use crate::helpers::*;
use crate::ids::SHURI_THE_BLACK_PANTHER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Shuri, the Black Panther: Lifelink
// Whenever Shuri attacks, draw a card if you control three or more artifacts. Then if you control six or more artifacts, creatures you control get +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    let artifacts = || ObjectFilter::permanent().with_type(CardType::Artifact);
    CardDefinition::creature(
        SHURI_THE_BLACK_PANTHER,
        "Shuri, the Black Panther",
        "{G}{W}",
        &["Human", "Noble", "Hero"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        // Not an intervening "if" (rule 603.4): each count is made as the
        // ability resolves.
        Ability::when_attacks(Effect::seq(vec![
            Effect::when(control_at_least(artifacts(), 3), Effect::draw(1)),
            Effect::when(control_at_least(artifacts(), 6), pump_team(2, 2)),
        ]))
        .with_text("Whenever Shuri attacks, draw a card if you control three or more artifacts. Then if you control six or more artifacts, creatures you control get +2/+2 until end of turn."),
    )
}
