use crate::helpers::*;
use crate::ids::UNDERCITY_PLAGUE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Undercity Plague: Target player loses 1 life, discards a card, then sacrifices a permanent of their choice.
// Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that creature deals combat damage to a player, its controller may cast a copy of the encoded card without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNDERCITY_PLAGUE, "Undercity Plague", "{4}{B}{B}")
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                lose(1, PlayerRef::Target(0)),
                discard_for(1, PlayerRef::Target(0)),
                Effect::PlayerSacrifices {
                    player: PlayerRef::Target(0),
                    filter: ObjectFilter::permanent(),
                    count: Amount::Fixed(1),
                },
            ]),
        )
        .cipher()
}
