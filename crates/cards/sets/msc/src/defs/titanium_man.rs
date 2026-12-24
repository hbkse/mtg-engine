use crate::ids::TITANIUM_MAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Titanium Man: Whenever Titanium Man attacks, choose one —
// • Titanium Man gains flying until end of turn.
// • Titanium Man deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TITANIUM_MAN,
        "Titanium Man",
        "{2}{B}{B}",
        &["Human", "Villain"],
        3,
        4,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_attacks(),
            None,
            vec![
                (vec![], Effect::gain_keyword(Objects::This, Keyword::Flying)),
                (vec![TargetSpec::any_target()], Effect::damage(1, 0)),
            ],
            false,
        )
        .with_text("Whenever Titanium Man attacks, choose one —\n• Titanium Man gains flying until end of turn.\n• Titanium Man deals 1 damage to any target."),
    )
}
