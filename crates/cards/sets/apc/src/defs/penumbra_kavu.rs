use crate::ids::PENUMBRA_KAVU;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Penumbra Kavu: When this creature dies, create a 3/3 black Kavu creature token.
pub fn card() -> CardDefinition {
    // No Scryfall token set prints it.
    let kavu = CardDefinition::creature_token("Kavu", &[Color::Black], &["Kavu"], 3, 3);
    CardDefinition::creature(PENUMBRA_KAVU, "Penumbra Kavu", "{4}{G}", &["Kavu"], 3, 3)
        .with_ability(
            Ability::when_dies(Effect::create_tokens(kavu, 1))
                .with_text("When this creature dies, create a 3/3 black Kavu creature token."),
        )
}
