use crate::helpers::*;
use crate::ids::ENTROPIC_EIDOLON;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Entropic Eidolon: {B}, Sacrifice this creature: Target player loses 1 life and you gain 1 life.
// Whenever you cast a multicolored spell, you may return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENTROPIC_EIDOLON,
        "Entropic Eidolon",
        "{3}{B}",
        &["Spirit"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::SacrificeThis],
            vec![TargetSpec::player()],
            Effect::seq(vec![
                lose(1, PlayerRef::Target(0)),
                Effect::gain_life(1),
            ]),
        )
        .with_text("{B}, Sacrifice this creature: Target player loses 1 life and you gain 1 life."),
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
