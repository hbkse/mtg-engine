use crate::helpers::*;
use crate::ids::TRI_SENTINEL_ACT_OF_VENGEANCE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Tri-Sentinel, Act of Vengeance: Flying, menace, trample
// When Tri-Sentinel enters, for each opponent, Tri-Sentinel deals 3 damage to up to one target creature that player controls.
// Unearth {7} ({7}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRI_SENTINEL_ACT_OF_VENGEANCE,
        "Tri-Sentinel, Act of Vengeance",
        "{7}",
        &["Robot", "Villain"],
        7,
        7,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Flying, Menace, Trample])
    .with_ability(
        // "For each opponent", with two players: your one opponent.
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature()).optional()],
            Effect::damage(3, 0),
        )
        .with_text("When Tri-Sentinel enters, for each opponent, Tri-Sentinel deals 3 damage to up to one target creature that player controls."),
    )
    .with_ability(Ability::unearth("{7}"))
}
