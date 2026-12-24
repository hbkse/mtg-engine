use crate::helpers::*;
use crate::ids::PETER_PARKER_AMAZING_SPIDER_MAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Peter Parker: When Peter Parker enters, create a 2/1 green Spider creature token with reach.
// {1}{G}{W}{U}: Transform Peter Parker. Activate only as a sorcery.
// // Amazing Spider-Man: Vigilance, reach
// Each legendary spell you cast that's one or more colors has web-slinging {G}{W}{U}. (You may cast a spell for its web-slinging cost if you also return a tapped creature you control to its owner's hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PETER_PARKER_AMAZING_SPIDER_MAN,
        "Peter Parker",
        "{1}{W}",
        &["Human", "Scientist", "Hero"],
        0,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("spm", token_ids::SPIDER_2_1_GREEN), 1),
        )
        .with_text(
            "When Peter Parker enters, create a 2/1 green Spider creature token with reach.",
        ),
    )
    .with_ability(transform_ability(
        "{1}{G}{W}{U}",
        "{1}{G}{W}{U}: Transform Peter Parker. Activate only as a sorcery.",
    ))
    .with_modal_back_face(
        CardDefinition::creature(
            PETER_PARKER_AMAZING_SPIDER_MAN,
            "Amazing Spider-Man",
            "{1}{G}{W}{U}",
            &["Spider", "Human", "Hero"],
            4,
            4,
        )
        .legendary()
        .with_keywords(&[Keyword::Vigilance, Keyword::Reach])
        .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: ObjectFilter::spell()
                .supertype(Supertype::Legendary)
                .with(Predicate::Color(Color::ALL.to_vec())),
            ability: Box::new(Ability::web_slinging("{G}{W}{U}")),
        })),
    )
}
