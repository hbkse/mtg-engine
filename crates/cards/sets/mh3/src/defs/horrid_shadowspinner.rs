use crate::ids::HORRID_SHADOWSPINNER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Horrid Shadowspinner: Lifelink
// Whenever this creature attacks, you may draw cards equal to its power. If you do, discard that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HORRID_SHADOWSPINNER, "Horrid Shadowspinner", "{1}{U}{B}", &["Horror"], 2, 3)
        .with_keywords(&[Keyword::Lifelink])
        .with_ability(
            Ability::when_attacks(Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    // "That many" is its power as you chose to draw (ruling).
                    Effect::call_amount(
                        "power",
                        Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        },
                    ),
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::named("power"),
                    },
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: Some(Amount::named("power")),
                    },
                ])),
            })
            .with_text("Whenever this creature attacks, you may draw cards equal to its power. If you do, discard that many cards."),
        )
}
