use crate::ids::HANDS_OF_BINDING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hands of Binding: Tap target creature an opponent controls. That creature doesn't untap during its controller's next untap step.
// Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that creature deals combat damage to a player, its controller may cast a copy of the encoded card without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HANDS_OF_BINDING, "Hands of Binding", "{1}{U}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls(),
            )],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
            ]),
        )
        .cipher()
}
