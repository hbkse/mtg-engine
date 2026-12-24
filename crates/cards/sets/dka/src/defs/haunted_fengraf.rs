use crate::helpers::*;
use crate::ids::HAUNTED_FENGRAF;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;

// Haunted Fengraf: {T}: Add {C}.
// {3}, {T}, Sacrifice this land: Return a creature card at random from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::land(HAUNTED_FENGRAF, "Haunted Fengraf")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseAtRandom {
                        among: Objects::Matching(creature_card_in_your_graveyard()),
                        filter: creature_card_in_your_graveyard(),
                        count: 1,
                    }.named("chosen"),
                    Effect::ReturnToHand(Objects::named("chosen")),
                ]),
            )
            .with_text("{3}, {T}, Sacrifice this land: Return a creature card at random from your graveyard to your hand."),
        )
}
