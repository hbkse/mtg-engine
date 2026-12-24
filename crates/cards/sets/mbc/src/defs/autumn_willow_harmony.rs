use crate::helpers::*;
use crate::ids::AUTUMN_WILLOW_HARMONY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::Predicate;

// Autumn Willow, Harmony: Hexproof
// When Autumn Willow enters, create a 1/1 green Forest Dryad land creature token. (It's affected by summoning sickness.)
// Whenever you tap a land creature for mana, add an additional {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AUTUMN_WILLOW_HARMONY,
        "Autumn Willow, Harmony",
        "{3}{G}{G}",
        &["Avatar"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Hexproof])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("bro", token_ids::FOREST_DRYAD),
            1,
        ))
        .with_text(
            "When Autumn Willow enters, create a 1/1 green Forest Dryad land creature token.",
        ),
    )
    // Rule 605.1b: a triggered mana ability, resolving at once.
    .with_ability(
        Ability::triggered(
            Trigger::TappedForMana(
                creatures_you_control().with(Predicate::Type(vec![CardType::Land])),
            ),
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green])),
        )
        .with_text("Whenever you tap a land creature for mana, add an additional {G}."),
    )
}
