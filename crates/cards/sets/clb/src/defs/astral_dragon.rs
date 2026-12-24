use crate::helpers::*;
use crate::ids::ASTRAL_DRAGON;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Astral Dragon: Flying
// Project Image — When this creature enters, create two tokens that are copies of target noncreature permanent, except they're 3/3 Dragon creatures in addition to their other types, and they have flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ASTRAL_DRAGON, "Astral Dragon", "{6}{U}{U}", &["Dragon"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent().not_type(CardType::Creature),
                )],
                // Rule 707.9: the exceptions are part of the copy.
                Effect::CreateTokenCopies {
                    tapped: false,
                    of: Objects::Target(0),
                    count: Amount::Fixed(2),
                    extra: vec![Ability::Keyword(Keyword::Flying)],
                    extra_subtypes: vec![],
                    player: None,
                    except: CopyExceptions {
                        add_types: vec![CardType::Creature],
                        add_subtypes: strings(&["Dragon"]),
                        power_toughness: Some((3, 3)),
                        ..Default::default()
                    },
                    attached_to: None,
                },
            )
            .with_text("Project Image — When this creature enters, create two tokens that are copies of target noncreature permanent, except they're 3/3 Dragon creatures in addition to their other types, and they have flying."),
        )
}
