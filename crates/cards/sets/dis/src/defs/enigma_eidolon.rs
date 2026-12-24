use crate::helpers::*;
use crate::ids::ENIGMA_EIDOLON;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Enigma Eidolon: {U}, Sacrifice this creature: Target player mills three cards.
// Whenever you cast a multicolored spell, you may return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENIGMA_EIDOLON,
        "Enigma Eidolon",
        "{3}{U}",
        &["Spirit"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::SacrificeThis],
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(3),
            },
        )
        .with_text("{U}, Sacrifice this creature: Target player mills three cards."),
    )
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::casts(Who::You, ObjectFilter::spell().multicolored()),
            None,
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::This)),
            },
        )
        .with_text("Whenever you cast a multicolored spell, you may return this card from your graveyard to your hand."),
    )
}
