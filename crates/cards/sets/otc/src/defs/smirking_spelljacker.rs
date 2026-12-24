use crate::ids::SMIRKING_SPELLJACKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Smirking Spelljacker: Flash
// Flying
// When this creature enters, exile target spell an opponent controls.
// Whenever this creature attacks, if a card is exiled with it, you may cast the exiled card without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SMIRKING_SPELLJACKER,
        "Smirking Spelljacker",
        "{4}{U}",
        &["Djinn", "Wizard", "Rogue"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::spell().opponent_controls())],
            Effect::ExileWithSource(Objects::Target(0)),
        )
        .with_text("When this creature enters, exile target spell an opponent controls."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::ExiledWithThis,
                    what: Aggregate::Count,
                },
                n: 1,
            },
            vec![],
            // Rule 607.3: each of them if it exiled several.
            Effect::cast_any_number(Objects::ExiledWithThis, true),
        )
        .with_text("Whenever this creature attacks, if a card is exiled with it, you may cast the exiled card without paying its mana cost."),
    )
}
