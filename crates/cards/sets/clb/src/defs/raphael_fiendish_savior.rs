use crate::helpers::*;
use crate::ids::RAPHAEL_FIENDISH_SAVIOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Raphael, Fiendish Savior: Flying
// Other Demons, Devils, Imps, and Tieflings you control get +1/+1 and have lifelink.
// At the beginning of each end step, if a creature card was put into your graveyard from anywhere this turn, create a 1/1 red Devil creature token with "When this token dies, it deals 1 damage to any target."
pub fn card() -> CardDefinition {
    let fiends = || {
        ObjectFilter::permanent()
            .any_of(
                ["Demon", "Devil", "Imp", "Tiefling"]
                    .map(|kind| ObjectFilter::permanent().subtype(kind))
                    .to_vec(),
            )
            .you_control()
            .other()
    };
    CardDefinition::creature(RAPHAEL_FIENDISH_SAVIOR, "Raphael, Fiendish Savior", "{3}{B}{R}", &["Devil", "Noble"], 4, 4)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::anthem(fiends(), 1, 1))
        .with_ability(Ability::grant(fiends(), Keyword::Lifelink))
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::happened_this_turn(
                    EventFilter::new(EventKind::ZoneChange)
                        .to(FilterZone::Graveyard)
                        .object(
                            ObjectFilter::card_in_graveyard()
                                .with_type(CardType::Creature)
                                .token(false)
                                .you_own(),
                        ),
                ),
                vec![],
                Effect::create_tokens(token("clb", token_ids::DEVIL), 1),
            )
            .with_text("At the beginning of each end step, if a creature card was put into your graveyard from anywhere this turn, create a 1/1 red Devil creature token with \"When this token dies, it deals 1 damage to any target.\""),
        )
}
