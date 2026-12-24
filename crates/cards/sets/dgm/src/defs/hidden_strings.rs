use crate::ids::HIDDEN_STRINGS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hidden Strings: You may tap or untap target permanent, then you may tap or untap another target permanent.
// Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that creature deals combat damage to a player, its controller may cast a copy of the encoded card without paying its mana cost.)
pub fn card() -> CardDefinition {
    let twiddle = |i: usize| Effect::Optional {
        effect: Box::new(Effect::ChoiceOf(vec![
            Effect::Tap(Objects::Target(i)),
            Effect::Untap(Objects::Target(i)),
        ])),
    };
    CardDefinition::sorcery(HIDDEN_STRINGS, "Hidden Strings", "{1}{U}")
        .spell(
            vec![
                TargetSpec::object(ObjectFilter::permanent()),
                TargetSpec::object(ObjectFilter::permanent()).different_from_target(0),
            ],
            Effect::seq(vec![twiddle(0), twiddle(1)]),
        )
        .cipher()
}
