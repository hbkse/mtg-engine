use crate::helpers::*;
use crate::ids::LEONARDOS_TECHNIQUE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Leonardo's Technique: Sneak {1}{W} (You may cast this spell for {1}{W} if you also return an unblocked attacker you control to hand during the declare blockers step.)
// Return one or two target creature cards each with mana value 3 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    let target = || TargetSpec::object(creature_card_in_your_graveyard().max_mana_value(3));
    CardDefinition::sorcery(LEONARDOS_TECHNIQUE, "Leonardo's Technique", "{3}{W}")
        .with_ability(Ability::sneak("{1}{W}"))
        .spell(
            vec![target(), target().optional()],
            Effect::PutOntoBattlefield {
                what: Objects::EachTarget,
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        )
}
