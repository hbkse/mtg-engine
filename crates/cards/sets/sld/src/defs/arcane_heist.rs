use crate::ids::ARCANE_HEIST;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Arcane Heist: You may cast target instant or sorcery card from an opponent's graveyard without paying its mana cost. If that spell would be put into their graveyard, exile it instead.
// Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that creature deals combat damage to a player, its controller may cast a copy of the encoded card without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ARCANE_HEIST, "Arcane Heist", "{2}{U}{U}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .any_type(&[CardType::Instant, CardType::Sorcery])
                    .opponent_controls(),
            )],
            // Rule 608.2g: cast while this resolves.
            Effect::CastIfAble {
                less: 0,
                any_mana: false,
                transformed: false,
                face_down: false,
                spell_max_mana_value: None,
                spells: None,
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                free: true,
                optional: true,
                exiled_instead_of_graveyard: true,
                cost: None,
            },
        )
        .cipher()
}
