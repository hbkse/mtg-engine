use crate::ids::SKITTERBEAM_BATTALION;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};

// Skitterbeam Battalion: Prototype {3}{R}{R} — 2/2 (You may cast this spell with different mana cost, color, and size. It keeps its abilities and types.)
// Trample, haste
// When this creature enters, if you cast it, create two tokens that are copies of it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKITTERBEAM_BATTALION,
        "Skitterbeam Battalion",
        "{9}",
        &["Construct"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_prototype("{3}{R}{R}", 2, 2)
    .with_keywords(&[Trample, Haste])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::YouCastIt,
            vec![],
            // Rule 719.3d: copies of a prototyped permanent are prototyped.
            Effect::CreateTokenCopies {
                attached_to: None,
                tapped: false,
                of: Objects::This,
                count: Amount::Fixed(2),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: Default::default(),
            },
        )
        .with_text(
            "When this creature enters, if you cast it, create two tokens that are copies of it.",
        ),
    )
}
