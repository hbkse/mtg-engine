use crate::helpers::*;
use crate::ids::KEMBA_KHA_ENDURING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kemba, Kha Enduring: Whenever Kemba or another Cat you control enters, attach up to one target Equipment you control to that creature.
// Equipped creatures you control get +1/+1.
// {3}{W}{W}: Create a 2/2 white Cat creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEMBA_KHA_ENDURING,
        "Kemba, Kha Enduring",
        "{1}{W}",
        &["Cat", "Cleric"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().you_control().subtype("Cat").other(),
            ])),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Equipment").you_control(),
            )
            .optional()],
            Effect::Attach {
                what: Objects::Target(0),
                to: Objects::Triggering,
            },
        )
        .with_text("Whenever Kemba or another Cat you control enters, attach up to one target Equipment you control to that creature."),
    )
    .with_ability(Ability::anthem(creatures_you_control().equipped(true), 1, 1))
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}{W}")],
            vec![],
            Effect::create_tokens(token("one", token_ids::CAT_2_2_WHITE), 1),
        )
        .with_text("{3}{W}{W}: Create a 2/2 white Cat creature token."),
    )
}
