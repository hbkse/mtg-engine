use crate::helpers::*;
use crate::ids::DESERT_WARFARE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Desert Warfare: Whenever you sacrifice a Desert and whenever a Desert card is put into your graveyard from your hand or library, put that card onto the battlefield under your control at the beginning of your next end step.
// At the beginning of combat on your turn, if you control five or more Deserts, create that many 1/1 red, green, and white Sand Warrior creature tokens. They gain haste.
pub fn card() -> CardDefinition {
    let deserts = || ObjectFilter::permanent().subtype("Desert").you_control();
    let desert_card = || {
        ObjectFilter::card_in_graveyard()
            .you_own()
            .subtype("Desert")
    };
    CardDefinition::enchantment(DESERT_WARFARE, "Desert Warfare", "{3}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::sacrificed(deserts()),
                    Trigger::put_into_graveyard_from(desert_card(), FilterZone::Hand),
                    Trigger::put_into_graveyard_from(desert_card(), FilterZone::Library),
                ]),
                vec![],
                // Rule 603.7c: that card, only while it's still where it went.
                Effect::delayed(
                    DelayedAt::NextTime(Box::new(Trigger::your_end_step())),
                    Effect::put_onto_battlefield(Objects::Triggering),
                ),
            )
            .with_text("Whenever you sacrifice a Desert and whenever a Desert card is put into your graveyard from your hand or library, put that card onto the battlefield under your control at the beginning of your next end step."),
        )
        .with_ability(
            // Rule 603.4: an intervening "if" clause.
            Ability::triggered_if(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                control_at_least(deserts(), 5),
                vec![],
                Effect::seq(vec![
                    // Rule 608.2h: the Deserts as it resolves.
                    Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("m3c", token_ids::SAND_WARRIOR),
                        count(deserts()),
                    )
                    .named("created"),
                    // Rule 611.2a: no stated duration.
                    gains_keyword_indefinitely(Objects::named("created"), Keyword::Haste),
                ]),
            )
            .with_text("At the beginning of combat on your turn, if you control five or more Deserts, create that many 1/1 red, green, and white Sand Warrior creature tokens. They gain haste."),
        )
}
