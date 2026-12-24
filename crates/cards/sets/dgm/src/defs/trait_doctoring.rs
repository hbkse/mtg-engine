use crate::ids::TRAIT_DOCTORING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Trait Doctoring: Change the text of target permanent by replacing all instances of one color word with another or one basic land type with another until end of turn.
// Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that creature deals combat damage to a player, its controller may cast a copy of the encoded card without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRAIT_DOCTORING, "Trait Doctoring", "{U}")
        .spell(
            vec![TargetSpec::permanent()],
            // Rules 612.1 / 611.2a: either kind of word, this turn.
            Effect::change_text_until_end_of_turn(Objects::Target(0), None),
        )
        .cipher()
}
