use crate::helpers::*;
use crate::ids::JOEL_RESOLUTE_SURVIVOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Joel, Resolute Survivor: Menace
// Whenever a creature token dies, put a +1/+1 counter on Joel and draw a card. This ability triggers only once each turn.
// Partner—Survivors (You can have two commanders if both have this ability.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(JOEL_RESOLUTE_SURVIVOR, "Joel, Resolute Survivor", "{3}{B}{G}", &["Human", "Survivor"], 4, 4)
        .legendary()
        .with_keywords(&[Keyword::Menace, Keyword::Partner])
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().token(true)),
                vec![],
                Effect::seq(vec![plus_counter(Objects::This), Effect::draw(1)]),
            )
            .triggers_only_once_each_turn()
            .with_text("Whenever a creature token dies, put a +1/+1 counter on Joel and draw a card. This ability triggers only once each turn."),
        )
}
