use crate::helpers::creatures_you_control;
use crate::ids::MISTWAY_SPY;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::state::DelayedAt;

// Mistway Spy: Flying
// Disguise {1}{U} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
// When this creature is turned face up, until end of turn, whenever a creature you control deals combat damage to a player, investigate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MISTWAY_SPY, "Mistway Spy", "{U}", &["Merfolk", "Detective"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::disguise("{1}{U}"))
        .with_ability(
            Ability::triggered(
                Trigger::turned_face_up(),
                vec![],
                // Rule 603.7b: a delayed trigger with a stated duration.
                Effect::delayed(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::deals_damage(
                        creatures_you_control(),
                        Some(true),
                        DamageRecipient::Player(Who::Any),
                    ))),
                    Effect::investigate(),
                ),
            )
            .with_text("When this creature is turned face up, until end of turn, whenever a creature you control deals combat damage to a player, investigate."),
        )
}
