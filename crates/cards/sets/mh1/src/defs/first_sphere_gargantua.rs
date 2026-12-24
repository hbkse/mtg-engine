use crate::helpers::*;
use crate::ids::FIRST_SPHERE_GARGANTUA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// First-Sphere Gargantua: When this creature enters, you draw a card and you lose 1 life.
// Unearth {2}{B} ({2}{B}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRST_SPHERE_GARGANTUA,
        "First-Sphere Gargantua",
        "{4}{B}{B}",
        &["Phyrexian", "Horror"],
        5,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::draw(1),
            lose(1, PlayerRef::Controller),
        ]))
        .with_text("When this creature enters, you draw a card and you lose 1 life."),
    )
    .with_ability(Ability::unearth("{2}{B}"))
}
