use crate::helpers::*;
use crate::ids::TALUS_PALADIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Talus Paladin: Whenever this creature or another Ally you control enters, you may have Allies you control gain lifelink until end of turn, and you may put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TALUS_PALADIN,
        "Talus Paladin",
        "{3}{W}",
        &["Human", "Knight", "Ally"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![],
            Effect::seq(vec![
                Effect::Optional {
                    effect: Box::new(Effect::gain_keyword(
                        Objects::Matching(ObjectFilter::permanent().you_control().subtype("Ally")),
                        Keyword::Lifelink,
                    )),
                },
                Effect::Optional {
                    effect: Box::new(Effect::plus_one_counters_on_self(1)),
                },
            ]),
        )
        .with_text("Whenever this creature or another Ally you control enters, you may have Allies you control gain lifelink until end of turn, and you may put a +1/+1 counter on this creature."),
    )
}
