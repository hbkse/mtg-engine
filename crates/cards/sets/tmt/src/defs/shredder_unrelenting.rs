use crate::helpers::*;
use crate::ids::SHREDDER_UNRELENTING;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Shredder, Unrelenting: Sneak {3}{B} (You may cast this spell for {3}{B} if you also return an unblocked attacker you control to hand during the declare blockers step. He enters tapped and attacking.)
// Deathtouch
// Whenever Shredder enters or attacks, another target creature you control gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHREDDER_UNRELENTING,
        "Shredder, Unrelenting",
        "{4}{B}",
        &["Human", "Ninja"],
        6,
        4,
    )
    .legendary()
    .with_ability(Ability::sneak("{3}{B}"))
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
        )
        .with_text("Whenever Shredder enters or attacks, another target creature you control gains deathtouch until end of turn."),
    )
}
