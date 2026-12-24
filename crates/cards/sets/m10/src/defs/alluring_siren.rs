use crate::ids::ALLURING_SIREN;
use mtg_engine_core::ability::{Ability, Cost, Restriction, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Alluring Siren: {T}: Target creature an opponent controls attacks you this turn if able.
pub fn card() -> CardDefinition {
    // Rule 508.1d: one requirement for this turn, obeyed only by attacking
    // you (the effect's controller); none when it can't attack you for free.
    let requirement = Effect::restrict(
        Objects::Target(0),
        Restriction::attacks_player_this_turn_if_able(Who::You),
    );
    CardDefinition::creature(ALLURING_SIREN, "Alluring Siren", "{1}{U}", &["Siren"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature().opponent_controls()],
                requirement,
            )
            .with_text("{T}: Target creature an opponent controls attacks you this turn if able."),
        )
}
