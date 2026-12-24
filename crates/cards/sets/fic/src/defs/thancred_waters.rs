use crate::helpers::*;
use crate::ids::THANCRED_WATERS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thancred Waters: Flash
// Royal Guard — When Thancred Waters enters, another target legendary permanent you control gains indestructible for as long as you control Thancred Waters.
// Whenever you cast a noncreature spell, Thancred Waters gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THANCRED_WATERS,
        "Thancred Waters",
        "{4}{W}",
        &["Human", "Warrior"],
        3,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .supertype(Supertype::Legendary)
                    .you_control()
                    .other(),
            )],
            // Rule 611.2b: for as long as you control Thancred Waters.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::YouControlSource,
                effect: Box::new(Effect::gain_keyword(
                    Objects::Target(0),
                    Keyword::Indestructible,
                )),
            },
        )
        .with_text("Royal Guard — When Thancred Waters enters, another target legendary permanent you control gains indestructible for as long as you control Thancred Waters."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Indestructible),
        )
        .with_text("Whenever you cast a noncreature spell, Thancred Waters gains indestructible until end of turn."),
    )
}
