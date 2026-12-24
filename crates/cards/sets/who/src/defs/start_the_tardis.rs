use crate::ids::START_THE_TARDIS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Start the TARDIS: Surveil 2, then draw a card. You may planeswalk. (To surveil 2, look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
// Jump-start (You may cast this card from your graveyard by discarding a card in addition to paying its other costs. Then exile this card.)
pub fn card() -> CardDefinition {
    // "You may planeswalk" does nothing outside a Planechase game (ruling).
    CardDefinition::sorcery(START_THE_TARDIS, "Start the TARDIS", "{1}{U}")
        .with_ability(Ability::jump_start())
        .spell(
            vec![],
            Effect::seq(vec![Effect::surveil(2), Effect::draw(1)]),
        )
}
