use crate::helpers::*;
use crate::ids::CORI_STEEL_CUTTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cori-Steel Cutter: Equipped creature gets +1/+1 and has trample and haste.
// Flurry — Whenever you cast your second spell each turn, create a 1/1 white Monk creature token with prowess. You may attach this Equipment to it. (Whenever you cast a noncreature spell, the token gets +1/+1 until end of turn.)
// Equip {1}{R}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(CORI_STEEL_CUTTER, "Cori-Steel Cutter", "{1}{R}", "{1}{R}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
        .with_ability(
            Ability::triggered(
                Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("tdm", token_ids::MONK_1_1_WHITE), 1).named("created"),
                    Effect::Optional {
                        effect: Box::new(Effect::Attach {
                            what: Objects::This,
                            to: Objects::named("created"),
                        }),
                    },
                ]),
            )
            .with_text("Flurry — Whenever you cast your second spell each turn, create a 1/1 white Monk creature token with prowess. You may attach this Equipment to it."),
        )
}
