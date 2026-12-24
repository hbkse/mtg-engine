use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::mana::ManaType;

/// A Heartwood token (rule 111.10x): a red and green Heartwood artifact
/// token with "{T}: Add {R} or {G}."
pub fn token() -> CardDefinition {
    let mut c = CardDefinition::artifact_token("Heartwood", &["Heartwood"]).with_ability(
        Ability::tap_for_mana_of_choice(&[ManaType::Red, ManaType::Green]),
    );
    c.colors = vec![Color::Red, Color::Green];
    c.colors.sort();
    c
}
