use crate::ids::BLADE_JUGGLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Blade Juggler: Spectacle {2}{B} (You may cast this spell for its spectacle cost rather than its mana cost if an opponent lost life this turn.)
// When this creature enters, it deals 1 damage to you and you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLADE_JUGGLER,
        "Blade Juggler",
        "{4}{B}",
        &["Human", "Rogue"],
        3,
        2,
    )
    .with_ability(Ability::spectacle("{2}{B}"))
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Controller),
                amount: Amount::Fixed(1),
            },
            Effect::draw(1),
        ]))
        .with_text("When this creature enters, it deals 1 damage to you and you draw a card."),
    )
}
