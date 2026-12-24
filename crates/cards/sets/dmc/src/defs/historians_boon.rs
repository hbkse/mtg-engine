use crate::helpers::*;
use crate::ids::HISTORIANS_BOON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Historian's Boon: Whenever this enchantment or another nontoken enchantment you control enters, create a 1/1 white Soldier creature token.
// Whenever the final chapter ability of a Saga you control triggers, create a 4/4 white Angel creature token with flying and vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HISTORIANS_BOON, "Historian's Boon", "{3}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_enters(),
                    Trigger::enters(
                        ObjectFilter::permanent().with_type(CardType::Enchantment).token(false).you_control().other(),
                    ),
                ]),
                vec![],
                Effect::create_tokens(token("dmu", token_ids::SOLDIER_1_1_WHITE), 1),
            )
            .with_text("Whenever this enchantment or another nontoken enchantment you control enters, create a 1/1 white Soldier creature token."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::AbilityTriggered)
                        .source(ObjectFilter::permanent().subtype("Saga").you_control())
                        .with(EventPredicate::FinalChapter),
                ),
                vec![],
                Effect::create_tokens(token("khm", token_ids::ANGEL_4_4_WHITE_FLYING_VIGILANCE), 1),
            )
            .with_text("Whenever the final chapter ability of a Saga you control triggers, create a 4/4 white Angel creature token with flying and vigilance."),
        )
}
