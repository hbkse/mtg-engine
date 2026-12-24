use crate::helpers::*;
use crate::ids::OVERENCUMBERED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Overencumbered: Enchant opponent
// When this Aura enters, enchanted opponent creates a Clue token, a Food token, and a Junk token.
// At the beginning of combat on enchanted opponent's turn, that player may pay {1} for each artifact they control. If they don't, creatures can't attack this combat.
pub fn card() -> CardDefinition {
    let create = |id| {
        Effect::create_tokens_for(
            PlayerRef::EnchantedPlayer,
            token("pip", id),
            Amount::Fixed(1),
        )
    };
    CardDefinition::aura_enchanting_player(OVERENCUMBERED, "Overencumbered", "{1}{W}", ControllerFilter::Opponent)
        .with_ability(
            Ability::when_enters(Effect::create_together(vec![
                create(token_ids::CLUE),
                create(token_ids::FOOD),
                create(token_ids::JUNK),
            ]))
            .with_text("When this Aura enters, enchanted opponent creates a Clue token, a Food token, and a Junk token."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::step_begins_of(Step::BeginningOfCombat, PlayerRef::EnchantedPlayer),
                vec![],
                unless_paid(
                    PlayerRef::Triggering,
                    ResolutionCost::ManaAmount {
                        amount: count(
                            ObjectFilter::permanent()
                                .with_type(CardType::Artifact)
                                .triggering_player_controls(),
                        ),
                    },
                    // Rule 611.2c: it changes the rules of the game, so it covers
                    // every creature, those that arrive later too.
                    Effect::UntilEndOfCombat(Box::new(Effect::restrict(
                        Objects::Matching(ObjectFilter::creature()),
                        Restriction::CantAttack,
                    ))),
                ),
            )
            .with_text("At the beginning of combat on enchanted opponent's turn, that player may pay {1} for each artifact they control. If they don't, creatures can't attack this combat."),
        )
}
