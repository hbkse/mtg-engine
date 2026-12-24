use crate::helpers::{mana, opponents_creature};
use crate::ids::GELATINOUS_CUBE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gelatinous Cube: Engulf — When this creature enters, exile target non-Ooze creature an opponent controls until this creature leaves the battlefield.
// Dissolve — {X}{B}: Put target creature card with mana value X exiled with this creature into its owner's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GELATINOUS_CUBE, "Gelatinous Cube", "{2}{B}{B}", &["Ooze"], 4, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    opponents_creature().not_subtype("Ooze"),
                )],
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
            )
            .with_text("Engulf — When this creature enters, exile target non-Ooze creature an opponent controls until this creature leaves the battlefield."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{X}{B}")],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_exile()
                        .with_type(CardType::Creature)
                        .exiled_with_source()
                        .mana_value_amount(Amount::X),
                )],
                Effect::PutIntoGraveyard(Objects::Target(0)),
            )
            .with_text("Dissolve — {X}{B}: Put target creature card with mana value X exiled with this creature into its owner's graveyard."),
        )
}
