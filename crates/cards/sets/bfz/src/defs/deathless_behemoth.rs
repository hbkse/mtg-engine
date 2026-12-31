use crate::helpers::*;
use crate::ids::DEATHLESS_BEHEMOTH;
use mtg_engine_core::ability::{Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Deathless Behemoth: Vigilance
// Sacrifice two Eldrazi Scions: Return this card from your graveyard to your hand. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHLESS_BEHEMOTH,
        "Deathless Behemoth",
        "{6}",
        &["Eldrazi"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        activated(
            vec![Cost::sacrifice_permanents(
                // "Eldrazi Scions": both subtypes.
                ObjectFilter::permanent()
                    .subtype("Eldrazi")
                    .with(Predicate::Subtype(vec!["Scion".into()]))
                    .you_control(),
                2,
                vec![],
            )],
            vec![],
            Effect::ReturnToHand(Objects::This),
            true,
            true,
            None,
        )
        .with_text("Sacrifice two Eldrazi Scions: Return this card from your graveyard to your hand. Activate only as a sorcery."),
    )
}
