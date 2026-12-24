use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaCost;

/// The Incubator token (rules 111.10i, 701.53b): a double-faced token whose
/// front face is a colorless Incubator artifact with "{2}: Transform this
/// artifact." and whose back face is a 0/0 colorless Phyrexian artifact
/// creature (the data names it "Phyrexian").
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Incubator", &["Incubator"])
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{2}").unwrap())],
                vec![],
                Effect::Transform(Objects::This),
            )
            .with_text("{2}: Transform this artifact."),
        )
        .with_back_face(
            CardDefinition::creature_token("Phyrexian", &[], &["Phyrexian"], 0, 0)
                .also_type(CardType::Artifact),
        )
}
