use crate::helpers::*;
use crate::ids::THE_APPRENTICES_FOLLY;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::ability::{Ability, CopyExceptions};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Apprentice's Folly: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — Choose target nontoken creature you control that doesn't have the same name as a token you control. Create a token that's a copy of it, except it isn't legendary, is a Reflection in addition to its other types, and has haste.
// III — Sacrifice all Reflections you control.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_APPRENTICES_FOLLY, "The Apprentice's Folly", "{2}{U}{R}")
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![TargetSpec::object(
                    creatures_you_control()
                        .token(false)
                        .different_name_from(ObjectFilter::permanent().token(true).you_control()),
                )],
                Effect::CreateTokenCopies {
                    attached_to: None,
                    tapped: false,
                    of: Objects::Target(0),
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: CopyExceptions {
                        not_legendary: true,
                        add_subtypes: vec!["Reflection".to_string()],
                        add_abilities: vec![Ability::Keyword(Haste)],
                        ..Default::default()
                    },
},
            )
            .with_text("I, II — Choose target nontoken creature you control that doesn't have the same name as a token you control. Create a token that's a copy of it, except it isn't legendary, is a Reflection in addition to its other types, and has haste."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::sacrifice(Objects::Matching(
                    ObjectFilter::permanent().subtype("Reflection").you_control(),
                )),
            )
            .with_text("III — Sacrifice all Reflections you control."),
        )
}
