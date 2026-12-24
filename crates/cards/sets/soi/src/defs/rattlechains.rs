use crate::ids::RATTLECHAINS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rattlechains: Flash
// Flying
// When this creature enters, target Spirit gains hexproof until end of turn.
// You may cast Spirit spells as though they had flash.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RATTLECHAINS, "Rattlechains", "{1}{U}", &["Spirit"], 2, 1)
        .with_keywords(&[Keyword::Flash, Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent().subtype("Spirit"),
                )],
                Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
            )
            .with_text(
                "When this creature enters, target Spirit gains hexproof until end of turn.",
            ),
        )
        .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
            spells: ObjectFilter::spell().subtype("Spirit"),
        }))
}
