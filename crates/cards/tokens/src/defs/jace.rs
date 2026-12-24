use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

/// Rule 701.71a: "a blue Jace planeswalker token with 0 loyalty, '[−1]:
/// Surveil 1,' and '[−3]: Draw a card.'"
pub fn token() -> CardDefinition {
    let mut jace = CardDefinition::artifact_token("Jace", &["Jace"]);
    jace.types = vec![CardType::Planeswalker];
    jace.colors = vec![Color::Blue];
    jace.loyalty = Some(0);
    jace.abilities = vec![
        Ability::loyalty(-1, vec![], Effect::surveil(1)).with_text("−1: Surveil 1"),
        Ability::loyalty(-3, vec![], Effect::draw(1)).with_text("−3: Draw a card."),
    ]
    .into();
    jace
}
