use crate::ids::SISTER_REPENTIA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sister Repentia: Martyrdom — When this creature dies, you gain 2 life and draw two cards.
// Miracle {W}{B} (You may cast this card for its miracle cost when you draw it if it's the first card you drew this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SISTER_REPENTIA,
        "Sister Repentia",
        "{3}{W}{B}",
        &["Human", "Warrior"],
        5,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::seq(vec![Effect::gain_life(2), Effect::draw(2)]))
            .with_text("Martyrdom — When this creature dies, you gain 2 life and draw two cards."),
    )
    .with_ability(Ability::miracle("{W}{B}"))
}
