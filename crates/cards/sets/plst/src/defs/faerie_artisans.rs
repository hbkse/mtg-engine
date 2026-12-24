use crate::helpers::*;
use crate::ids::FAERIE_ARTISANS;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Faerie Artisans: Flying
// Whenever a nontoken creature an opponent controls enters, create a token that's a copy of that creature except it's an artifact in addition to its other types. Then exile all other tokens created with this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAERIE_ARTISANS,
        "Faerie Artisans",
        "{3}{U}",
        &["Faerie", "Artificer"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::enters(opponents_creatures().token(false)),
            vec![],
            Effect::seq(vec![
                token_copy(
                    Objects::Triggering,
                    CopyExceptions {
                        add_types: vec![CardType::Artifact],
                        ..Default::default()
                    },
                )
                .named("created"),
                // Rule 607.2c: the tokens this creature's ability made before, the new
                // one not linked yet.
                Effect::exile(Objects::LinkedToThis),
                Effect::Link(Objects::named("created")),
            ]),
        )
        .with_text(
            "Whenever a nontoken creature an opponent controls enters, create a token that's a copy of that creature except it's an artifact in addition to its other types. Then exile all other tokens created with this creature.",
        ),
    )
}
