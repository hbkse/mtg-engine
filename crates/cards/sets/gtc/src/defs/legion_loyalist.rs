use crate::helpers::*;
use crate::ids::LEGION_LOYALIST;
use mtg_engine_core::ability::{Ability, Keyword, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Legion Loyalist: Haste
// Battalion — Whenever this creature and at least two other creatures attack, creatures you control gain first strike and trample until end of turn and can't be blocked by creature tokens this turn.
pub fn card() -> CardDefinition {
    let yours = || Objects::Matching(creatures_you_control());
    CardDefinition::creature(
        LEGION_LOYALIST,
        "Legion Loyalist",
        "{R}",
        &["Goblin", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        // Rule 603.2: the other attackers are checked as it attacks.
        Ability::triggered(
            battalion(),
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(yours(), Keyword::FirstStrike),
                Effect::gain_keyword(yours(), Keyword::Trample),
                Effect::restrict(
                    yours(),
                    Restriction::CantBeBlockedBy(ObjectFilter::creature().token(true)),
                ),
            ]),
        )
        .with_text("Battalion — Whenever this creature and at least two other creatures attack, creatures you control gain first strike and trample until end of turn and can't be blocked by creature tokens this turn."),
    )
}
