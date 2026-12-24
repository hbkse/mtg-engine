use crate::helpers::*;
use crate::ids::HYSTRODON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Hystrodon: Trample
// Whenever this creature deals combat damage to a player, you may draw a card.
// Morph {1}{G}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HYSTRODON, "Hystrodon", "{4}{G}", &["Beast"], 3, 4)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                may(Effect::draw(1)),
            )
            .with_text(
                "Whenever this creature deals combat damage to a player, you may draw a card.",
            ),
        )
        .with_ability(Ability::morph("{1}{G}{G}"))
}
