use crate::helpers::*;
use crate::ids::VOIDWALK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Voidwalk: Exile target creature. Return it to the battlefield under its owner's control at the beginning of the next end step.
// Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that creature deals combat damage to a player, its controller may cast a copy of the encoded card without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VOIDWALK, "Voidwalk", "{3}{U}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // Rule 603.7c: the exiled card, fixed now.
                at_next_end_step(Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }),
            ]),
        )
        .cipher()
}
