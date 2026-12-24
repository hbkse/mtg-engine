use crate::helpers::*;
use crate::ids::HULKLING_YOUNG_AVENGER;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hulkling, Young Avenger: Flying
// Whenever you cast a noncreature spell, Hulkling becomes a copy of up to one other target creature until end of turn, except his name is Hulkling, Young Avenger, he's 4/4, and he has flying and this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HULKLING_YOUNG_AVENGER, "Hulkling, Young Avenger", "{2}{R}{R}", &["Kree", "Skrull", "Hero"], 4, 4)
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![TargetSpec::object(ObjectFilter::creature().other()).optional()],
            // Rules 707.9a-b: the exceptions are part of the copy effect.
            Effect::BecomeCopy {
                what: Objects::This,
                of: Objects::Target(0),
                except: CopyExceptions {
                    name: Some("Hulkling, Young Avenger".into()),
                    power_toughness: Some((4, 4)),
                    add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                    ..Default::default()
                },
                keep_this_ability: true,
                until_end_of_turn: true,
            },
        )
        .with_text("Whenever you cast a noncreature spell, Hulkling becomes a copy of up to one other target creature until end of turn, except his name is Hulkling, Young Avenger, he's 4/4, and he has flying and this ability."),
    )
}
