use crate::helpers::*;
use crate::ids::THE_INDOMITABLE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword::Trample, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// The Indomitable: Trample
// Whenever a creature you control deals combat damage to a player, draw a card.
// Crew 3
// You may cast this card from your graveyard as long as you control three or more tapped Pirates and/or Vehicles.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_INDOMITABLE, "The Indomitable", "{2}{U}{U}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 6)
        .with_keywords(&[Trample])
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    creatures_you_control(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text(
                "Whenever a creature you control deals combat damage to a player, draw a card.",
            ),
        )
        .with_ability(Ability::crew(3))
        // Rule 601.3: checked only as it begins to be cast.
        .with_ability(Ability::CastFromGraveyardIf(control_at_least(
            ObjectFilter::permanent()
                .subtype("Pirate")
                .subtype("Vehicle")
                .tapped(true),
            3,
        )))
}
