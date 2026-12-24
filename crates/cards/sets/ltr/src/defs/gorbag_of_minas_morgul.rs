use crate::helpers::*;
use crate::ids::GORBAG_OF_MINAS_MORGUL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Gorbag of Minas Morgul: Whenever a Goblin or Orc you control deals combat damage to a player, you may sacrifice it. When you do, choose one —
// • Draw a card.
// • Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GORBAG_OF_MINAS_MORGUL,
        "Gorbag of Minas Morgul",
        "{1}{B}",
        &["Orc", "Soldier"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::permanent()
                    .you_control()
                    .subtype("Goblin")
                    .subtype("Orc"),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().with(Predicate::Is(Objects::Triggering)),
                },
                // Rule 603.12: a reflexive trigger, its mode chosen as it's
                // put on the stack.
                then: Some(Box::new(Effect::reflexive_modal(
                    vec![
                        (vec![], Effect::draw(1)),
                        (
                            vec![],
                            Effect::create_tokens(token("ltr", token_ids::TREASURE), 1),
                        ),
                    ],
                    Amount::Fixed(1),
                    false,
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever a Goblin or Orc you control deals combat damage to a player, you may sacrifice it. When you do, choose one —\n• Draw a card.\n• Create a Treasure token."),
    )
}
